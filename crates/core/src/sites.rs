use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub client: String,
    pub email: String,
    pub tagline: String,
    pub about: String,
    pub phone: String,
    pub location: String,
    pub home: String,
    pub services: String,
    pub contact: String,
    pub updated_at: u64,
}

#[derive(Debug, Deserialize)]
pub struct Draft {
    pub name: String,
    #[serde(default)]
    pub client: String,
    #[serde(default)]
    pub email: String,
}

pub struct Store {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl Store {
    pub fn open(dir: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(&dir)?;
        Ok(Self {
            dir,
            lock: Mutex::new(()),
        })
    }

    pub fn list(&self) -> std::io::Result<Vec<Site>> {
        let _guard = self.lock.lock().expect("site lock");
        let mut sites = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path().join("site.json");
            if let Ok(raw) = fs::read_to_string(path) {
                if let Ok(site) = serde_json::from_str::<Site>(&raw) {
                    sites.push(site);
                }
            }
        }
        sites.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(sites)
    }

    pub fn get(&self, id: &str) -> std::io::Result<Option<Site>> {
        if !valid_id(id) {
            return Ok(None);
        }
        let path = self.dir.join(id).join("site.json");
        match fs::read_to_string(path) {
            Ok(raw) => Ok(serde_json::from_str(&raw).ok()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }

    pub fn create(&self, draft: &Draft) -> Result<Site, String> {
        let name = draft.name.trim();
        if name.is_empty() {
            return Err("A site name is required.".into());
        }
        let _guard = self.lock.lock().expect("site lock");
        let id = unique_id(&self.dir, &slug(name));
        let site = Site {
            id: id.clone(),
            name: name.to_string(),
            client: draft.client.trim().to_string(),
            email: draft.email.trim().to_string(),
            tagline: "A careful local practice online.".into(),
            about: format!("{name} was scaffolded for a local business engagement."),
            phone: String::new(),
            location: String::new(),
            home: format!("Welcome to {name}."),
            services: "Describe the work.".into(),
            contact: "Write with the work you need.".into(),
            updated_at: now(),
        };
        self.write(&site).map_err(|err| err.to_string())?;
        Ok(site)
    }

    pub fn save(&self, id: &str, mut site: Site) -> Result<Option<Site>, String> {
        if !valid_id(id) {
            return Ok(None);
        }
        let _guard = self.lock.lock().expect("site lock");
        if !self.dir.join(id).join("site.json").is_file() {
            return Ok(None);
        }
        if site.name.trim().is_empty() {
            return Err("A site name is required.".into());
        }
        site.id = id.to_string();
        site.name = site.name.trim().to_string();
        site.updated_at = now();
        self.write(&site).map_err(|err| err.to_string())?;
        Ok(Some(site))
    }

    pub fn files(&self, id: &str) -> Result<Vec<String>, String> {
        if !valid_id(id) {
            return Err("Unknown site.".into());
        }
        let root = self.dir.join(id);
        if !root.join("site.json").is_file() {
            return Err("Unknown site.".into());
        }
        let mut files = vec!["hugo.toml".into(), "site.json".into()];
        let content = root.join("content");
        if let Ok(entries) = fs::read_dir(content) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.ends_with(".md") {
                    files.push(format!("content/{name}"));
                }
            }
        }
        files.sort();
        Ok(files)
    }

    pub fn read_file(&self, id: &str, rel: &str) -> Result<Option<String>, String> {
        let path = self.safe_file(id, rel)?;
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }

    pub fn write_file(&self, id: &str, rel: &str, body: &str) -> Result<Option<Site>, String> {
        let path = self.safe_file(id, rel)?;
        let Some(mut site) = self.get(id).map_err(|err| err.to_string())? else {
            return Ok(None);
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        fs::write(&path, body).map_err(|err| err.to_string())?;
        if rel == "site.json" {
            site = serde_json::from_str(body).map_err(|err| err.to_string())?;
            site.id = id.to_string();
        } else if let Some(field) = content_field(rel) {
            let text = strip_front_matter(body);
            match field {
                "home" => site.home = text,
                "services" => site.services = text,
                "about" => site.about = text,
                "contact" => site.contact = text,
                _ => {}
            }
        }
        let saved = self.save(id, site)?;
        if rel == "hugo.toml" {
            fs::write(&path, body).map_err(|err| err.to_string())?;
        }
        Ok(saved)
    }

    fn safe_file(&self, id: &str, rel: &str) -> Result<PathBuf, String> {
        if !valid_id(id) {
            return Err("Unknown site.".into());
        }
        let allowed = rel == "hugo.toml"
            || rel == "site.json"
            || (rel.starts_with("content/")
                && rel.ends_with(".md")
                && !rel.contains("..")
                && rel.matches('/').count() == 1);
        if !allowed {
            return Err("That file is outside the site source.".into());
        }
        Ok(self.dir.join(id).join(rel))
    }

    pub fn preview(&self, id: &str, page: &str) -> std::io::Result<Option<String>> {
        let Some(site) = self.get(id)? else {
            return Ok(None);
        };
        Ok(Some(render(&site, page)))
    }

    fn write(&self, site: &Site) -> std::io::Result<()> {
        let root = self.dir.join(&site.id);
        fs::create_dir_all(root.join("content"))?;
        fs::create_dir_all(root.join("dist"))?;
        fs::write(root.join("site.json"), serde_json::to_vec_pretty(site)?)?;
        fs::write(root.join("hugo.toml"), hugo_toml(site))?;
        fs::write(root.join("content/_index.md"), format!("+++\ntitle = \"Home\"\n+++\n\n{}\n", site.home))?;
        fs::write(root.join("content/services.md"), format!("+++\ntitle = \"Services\"\n+++\n\n{}\n", site.services))?;
        fs::write(root.join("content/about.md"), format!("+++\ntitle = \"About\"\n+++\n\n{}\n", site.about))?;
        fs::write(root.join("content/contact.md"), format!("+++\ntitle = \"Contact\"\n+++\n\n{}\n", site.contact))?;
        for page in ["", "services", "about", "contact"] {
            let html = render(site, page);
            let dest = if page.is_empty() {
                root.join("dist/index.html")
            } else {
                let dir = root.join("dist").join(page);
                fs::create_dir_all(&dir)?;
                dir.join("index.html")
            };
            fs::write(dest, html)?;
        }
        Ok(())
    }
}

fn render(site: &Site, page: &str) -> String {
    let (title, body) = match page {
        "services" => ("Services", site.services.as_str()),
        "about" => ("About", site.about.as_str()),
        "contact" => ("Contact", site.contact.as_str()),
        _ => ("Home", site.home.as_str()),
    };
    let nav = ["", "services", "about", "contact"]
        .into_iter()
        .map(|item| {
            let label = match item {
                "services" => "Services",
                "about" => "About",
                "contact" => "Contact",
                _ => "Home",
            };
            let href = if item.is_empty() {
                format!("/preview/{}/", site.id)
            } else {
                format!("/preview/{}/{}/", site.id, item)
            };
            let current = if item == page || (page.is_empty() && item.is_empty()) {
                " aria-current=\"page\""
            } else {
                ""
            };
            format!("<a href=\"{href}\"{current}>{label}</a>")
        })
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{} · {}</title><style>body{{margin:0;background:#fafafa;color:#171717;font:16px/1.5 Geist,ui-sans-serif,sans-serif}}a{{text-decoration:none}}main{{width:min(42rem,calc(100% - 2rem));margin:0 auto;padding:2rem 0 4rem}}nav{{display:flex;gap:1rem;padding:1rem 0;border-bottom:1px solid #ebebeb}}a{{color:inherit}}h1{{font-size:1.5rem;font-weight:600}}p{{max-width:66ch;white-space:pre-wrap}}.muted{{color:#4d4d4d}}</style></head><body><main><nav>{nav}</nav><p class=\"muted\">{}</p><h1>{}</h1><p>{}</p><p class=\"muted\">{}{}</p></main></body></html>",
        escape(title),
        escape(&site.name),
        escape(&site.tagline),
        escape(if page.is_empty() { &site.name } else { title }),
        escape(body),
        escape(&site.email),
        if site.phone.is_empty() { String::new() } else { format!(" · {}", escape(&site.phone)) },
    )
}

fn hugo_toml(site: &Site) -> String {
    format!(
        "title = \"{}\"\nbaseURL = \"/preview/{}/\"\n\n[params]\n  tagline = \"{}\"\n  about = \"{}\"\n\n[params.contact]\n  email = \"{}\"\n  phone = \"{}\"\n  address = \"{}\"\n",
        site.name.replace('"', "'"),
        site.id,
        site.tagline.replace('"', "'"),
        site.about.replace('"', "'"),
        site.email.replace('"', "'"),
        site.phone.replace('"', "'"),
        site.location.replace('"', "'"),
    )
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn content_field(rel: &str) -> Option<&'static str> {
    match rel {
        "content/_index.md" => Some("home"),
        "content/services.md" => Some("services"),
        "content/about.md" => Some("about"),
        "content/contact.md" => Some("contact"),
        _ => None,
    }
}

fn strip_front_matter(body: &str) -> String {
    let trimmed = body.trim_start();
    if let Some(rest) = trimmed.strip_prefix("+++") {
        if let Some(end) = rest.find("+++") {
            return rest[end + 3..].trim().to_string();
        }
    }
    body.trim().to_string()
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in name.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "site".into() } else { out }
}

fn unique_id(dir: &Path, base: &str) -> String {
    let mut id = base.to_string();
    let mut n = 2;
    while dir.join(&id).exists() {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_site_and_preview() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().to_path_buf()).unwrap();
        let site = store
            .create(&Draft {
                name: "North Studio".into(),
                client: "Ada".into(),
                email: "ada@example.com".into(),
            })
            .unwrap();
        assert_eq!(site.id, "north-studio");
        let html = store.preview(&site.id, "").unwrap().unwrap();
        assert!(html.contains("North Studio"));
        assert!(dir.path().join("north-studio/hugo.toml").is_file());
        let files = store.files(&site.id).unwrap();
        assert!(files.iter().any(|file| file == "content/_index.md"));
        store
            .write_file(
                &site.id,
                "content/_index.md",
                "+++\ntitle = \"Home\"\n+++\n\nA quieter home page.\n",
            )
            .unwrap();
        let saved = store.get(&site.id).unwrap().unwrap();
        assert_eq!(saved.home, "A quieter home page.");
    }
}
