use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::ffi::{CStr, CString};
use std::fs;
use std::net::{Ipv4Addr, Ipv6Addr};

const SKIP_FS: &[&str] = &[
    "autofs",
    "bpf",
    "cgroup",
    "cgroup2",
    "configfs",
    "debugfs",
    "devpts",
    "devtmpfs",
    "fusectl",
    "hugetlbfs",
    "mqueue",
    "nsfs",
    "proc",
    "pstore",
    "rpc_pipefs",
    "securityfs",
    "sysfs",
    "tracefs",
    "binfmt_misc",
];

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub hostname: String,
    pub uptime: String,
    pub load: String,
    pub cpus: usize,
    pub memory: String,
    pub memory_pct: u32,
    pub disk: String,
    pub disk_pct: u32,
    pub disk_mount: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Mount {
    pub path: String,
    pub fstype: String,
    pub used: String,
    pub size: String,
    pub avail: String,
    pub used_pct: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Interface {
    pub name: String,
    pub state: String,
    pub addresses: String,
}

pub fn read() -> Snapshot {
    let mut snapshot = Snapshot {
        hostname: hostname(),
        uptime: read_uptime(),
        load: read_load(),
        cpus: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1),
        memory: String::new(),
        memory_pct: 0,
        disk: String::new(),
        disk_pct: 0,
        disk_mount: String::new(),
    };
    let (memory, memory_pct) = read_memory();
    snapshot.memory = memory;
    snapshot.memory_pct = memory_pct;
    let mounts = mounts();
    if let Some(root) = mounts
        .iter()
        .find(|mount| mount.path == "/")
        .or_else(|| mounts.first())
    {
        snapshot.disk = format!("{} of {}", root.used, root.size);
        snapshot.disk_pct = root.used_pct;
        snapshot.disk_mount = root.path.clone();
    }
    snapshot
}

fn skip_mount(path: &str) -> bool {
    path == "/dev"
        || path.starts_with("/dev/")
        || path == "/proc"
        || path.starts_with("/proc/")
        || path == "/sys"
        || path.starts_with("/sys/")
        || matches!(path, "/etc/hosts" | "/etc/hostname" | "/etc/resolv.conf")
}

pub fn mounts() -> Vec<Mount> {
    let Ok(raw) = fs::read_to_string("/proc/mounts") else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for line in raw.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 3 {
            continue;
        }
        let path = unescape(fields[1]);
        let fstype = fields[2];
        if SKIP_FS.contains(&fstype) || skip_mount(&path) || !seen.insert(path.clone()) {
            continue;
        }
        let Some((total, free)) = statfs_bytes(&path) else {
            continue;
        };
        if total == 0 {
            continue;
        }
        let used = total.saturating_sub(free);
        out.push(Mount {
            path,
            fstype: fstype.to_string(),
            used: bytes(used),
            size: bytes(total),
            avail: bytes(free),
            used_pct: ((used * 100) / total) as u32,
        });
    }
    out
}

pub fn interfaces() -> Vec<Interface> {
    let mut grouped: BTreeMap<String, (bool, Vec<String>)> = BTreeMap::new();
    unsafe {
        let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut list) != 0 {
            return Vec::new();
        }
        let mut cursor = list;
        while !cursor.is_null() {
            let item = &*cursor;
            if !item.ifa_name.is_null() {
                let name = CStr::from_ptr(item.ifa_name).to_string_lossy().into_owned();
                let up = item.ifa_flags & libc::IFF_UP as u32 != 0;
                let entry = grouped.entry(name).or_insert((up, Vec::new()));
                entry.0 = entry.0 || up;
                if let Some(address) = sockaddr_text(item.ifa_addr) {
                    if !entry.1.contains(&address) {
                        entry.1.push(address);
                    }
                }
            }
            cursor = item.ifa_next;
        }
        libc::freeifaddrs(list);
    }
    grouped
        .into_iter()
        .map(|(name, (up, addresses))| Interface {
            name,
            state: if up { "up".to_string() } else { "down".to_string() },
            addresses: if addresses.is_empty() {
                "—".to_string()
            } else {
                addresses.join(", ")
            },
        })
        .collect()
}

fn sockaddr_text(addr: *const libc::sockaddr) -> Option<String> {
    if addr.is_null() {
        return None;
    }
    unsafe {
        match (*addr).sa_family as i32 {
            libc::AF_INET => {
                let inet = &*(addr as *const libc::sockaddr_in);
                let ip = Ipv4Addr::from(u32::from_be(inet.sin_addr.s_addr));
                Some(ip.to_string())
            }
            libc::AF_INET6 => {
                let inet = &*(addr as *const libc::sockaddr_in6);
                let ip = Ipv6Addr::from(inet.sin6_addr.s6_addr);
                Some(ip.to_string())
            }
            _ => None,
        }
    }
}

fn hostname() -> String {
    let mut buf = [0 as libc::c_char; 256];
    let rc = unsafe { libc::gethostname(buf.as_mut_ptr(), buf.len()) };
    if rc == 0 {
        let name = unsafe { CStr::from_ptr(buf.as_ptr()) }
            .to_string_lossy()
            .trim()
            .to_string();
        if !name.is_empty() {
            return name;
        }
    }
    fs::read_to_string("/etc/hostname")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "localhost".to_string())
}

fn read_uptime() -> String {
    let Ok(raw) = fs::read_to_string("/proc/uptime") else {
        return String::new();
    };
    let Some(first) = raw.split_whitespace().next() else {
        return String::new();
    };
    let Ok(seconds) = first.parse::<f64>() else {
        return String::new();
    };
    let total = seconds.max(0.0) as u64;
    let days = total / 86_400;
    let hours = (total % 86_400) / 3_600;
    let mins = (total % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

fn read_load() -> String {
    fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|raw| raw.split_whitespace().next().map(str::to_string))
        .unwrap_or_default()
}

fn read_memory() -> (String, u32) {
    let Ok(raw) = fs::read_to_string("/proc/meminfo") else {
        return (String::new(), 0);
    };
    let mut total = 0_u64;
    let mut avail = 0_u64;
    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else { continue };
        let Some(value) = parts.next() else { continue };
        let Ok(kib) = value.parse::<u64>() else { continue };
        match key {
            "MemTotal:" => total = kib * 1024,
            "MemAvailable:" => avail = kib * 1024,
            _ => {}
        }
    }
    if total == 0 {
        return (String::new(), 0);
    }
    let used = total.saturating_sub(avail);
    (
        format!("{} of {}", bytes(used), bytes(total)),
        ((used * 100) / total) as u32,
    )
}

fn statfs_bytes(path: &str) -> Option<(u64, u64)> {
    let c_path = CString::new(path).ok()?;
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statfs(c_path.as_ptr(), &mut stat) };
    if rc != 0 {
        return None;
    }
    let block = stat.f_bsize as u64;
    Some((stat.f_blocks as u64 * block, stat.f_bavail as u64 * block))
}

pub fn bytes(n: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;
    if n >= TB {
        format!("{:.1} TiB", n as f64 / TB as f64)
    } else if n >= GB {
        format!("{:.1} GiB", n as f64 / GB as f64)
    } else if n >= MB {
        format!("{:.0} MiB", n as f64 / MB as f64)
    } else {
        format!("{} KiB", n / KB)
    }
}

fn unescape(path: &str) -> String {
    path.replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes() {
        assert_eq!(bytes(512), "0 KiB");
        assert_eq!(bytes(2 * 1024 * 1024), "2 MiB");
        assert_eq!(bytes(3 * 1024 * 1024 * 1024), "3.0 GiB");
    }

    #[test]
    fn skips_container_runtime_mounts() {
        assert!(skip_mount("/proc/kcore"));
        assert!(skip_mount("/sys/firmware"));
        assert!(skip_mount("/dev/shm"));
        assert!(skip_mount("/etc/hosts"));
        assert!(!skip_mount("/"));
        assert!(!skip_mount("/home"));
    }

    #[test]
    fn reads_this_machine() {
        let snapshot = read();
        assert!(!snapshot.hostname.is_empty());
        assert!(snapshot.cpus >= 1);
        assert!(mounts().iter().any(|mount| mount.path == "/"));
        assert!(interfaces().iter().any(|iface| iface.name == "lo"));
    }
}
