use crate::docker;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use tokio::process::{Child, Command};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortMap {
    pub host: u16,
    pub container: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeMap {
    pub name: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub image: String,
    pub command: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub ports: Vec<PortMap>,
    #[serde(default)]
    pub volumes: Vec<VolumeMap>,
    #[serde(default = "default_health")]
    pub health: String,
    #[serde(default = "default_desired")]
    pub desired: String,
    #[serde(default)]
    pub catalog: bool,
    #[serde(default)]
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceStatus {
    #[serde(flatten)]
    pub service: Service,
    pub state: String,
    pub detail: String,
    pub engine: String,
    pub container: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineInfo {
    pub kind: String,
    pub detail: String,
    pub socket: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContainerRow {
    pub id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
    pub ports: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImageRow {
    pub id: String,
    pub tags: String,
    pub size: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct VolumeRow {
    pub name: String,
    pub driver: String,
    pub mount: String,
}

struct Live {
    child: Child,
}

pub struct Runtime {
    root: PathBuf,
    exe: PathBuf,
    dist: PathBuf,
    engine: Mutex<EngineInfo>,
    live: Mutex<BTreeMap<String, Live>>,
}

fn default_health() -> String {
    "/up".into()
}

fn default_desired() -> String {
    "running".into()
}

impl Runtime {
    pub async fn boot(root: PathBuf, exe: PathBuf, dist: PathBuf) -> std::io::Result<Arc<Self>> {
        fs::create_dir_all(root.join("services"))?;
        fs::create_dir_all(root.join("logs"))?;
        let engine = detect_engine().await;
        let runtime = Arc::new(Self {
            root,
            exe,
            dist,
            engine: Mutex::new(engine),
            live: Mutex::new(BTreeMap::new()),
        });
        runtime.remember_install()?;
        runtime.seed()?;
        runtime.migrate_legacy();
        let _ = runtime.start_desired().await;
        Ok(runtime)
    }

    pub async fn engine(&self) -> EngineInfo {
        self.engine.lock().await.clone()
    }

    pub fn list_specs(&self) -> Vec<Service> {
        let mut services = Vec::new();
        let dir = self.root.join("services");
        let Ok(entries) = fs::read_dir(dir) else {
            return services;
        };
        for entry in entries.flatten() {
            let path = entry.path().join("service.json");
            if let Ok(raw) = fs::read_to_string(path) {
                if let Ok(service) = serde_json::from_str::<Service>(&raw) {
                    services.push(service);
                }
            }
        }
        services.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        services
    }

    pub fn spec(&self, id: &str) -> Option<Service> {
        if !valid_id(id) {
            return None;
        }
        let raw = fs::read_to_string(self.root.join("services").join(id).join("service.json")).ok()?;
        serde_json::from_str(&raw).ok()
    }

    pub async fn statuses(&self) -> Vec<ServiceStatus> {
        let mut out = Vec::new();
        for service in self.list_specs() {
            out.push(self.status_of(service).await);
        }
        out
    }

    pub async fn status(&self, id: &str) -> Option<ServiceStatus> {
        let service = self.spec(id)?;
        Some(self.status_of(service).await)
    }

    pub async fn upstream(&self, id: &str) -> Option<String> {
        let status = self.status(id).await?;
        if status.state != "running" {
            return None;
        }
        let port = status.service.ports.first()?.host;
        Some(format!("http://127.0.0.1:{port}"))
    }

    pub fn service_for_path(&self, path: &str) -> Option<String> {
        for service in self.list_specs() {
            if path_belongs(path, &service) {
                return Some(service.id);
            }
        }
        None
    }

    pub async fn deploy(&self, mut service: Service) -> Result<ServiceStatus, String> {
        if !valid_id(&service.id) {
            return Err("Service id must be lowercase letters, digits, or dashes.".into());
        }
        if service.name.trim().is_empty() {
            service.name = service.id.clone();
        }
        if service.health.is_empty() {
            service.health = "/up".into();
        }
        if service.ports.is_empty() {
            service.ports.push(PortMap {
                host: self.next_port(),
                container: 8080,
            });
        }
        if service.desired.is_empty() {
            service.desired = "running".into();
        }
        self.write_spec(&service)?;
        self.write_compose(&service)?;
        if service.desired == "running" {
            self.start(&service.id).await?;
        }
        self.status(&service.id)
            .await
            .ok_or_else(|| "Service was not stored.".into())
    }

    pub async fn start(&self, id: &str) -> Result<ServiceStatus, String> {
        let mut service = self.spec(id).ok_or_else(|| "No such service.".to_string())?;
        service.desired = "running".into();
        self.write_spec(&service)?;
        let engine = self.engine().await;
        if engine.kind == "docker" {
            self.docker_up(&service).await?;
        } else {
            self.process_up(&service).await?;
        }
        self.append_log(id, &format!("start {}", service.name));
        self.status(id)
            .await
            .ok_or_else(|| "Service disappeared after start.".into())
    }

    pub async fn stop(&self, id: &str) -> Result<ServiceStatus, String> {
        let mut service = self.spec(id).ok_or_else(|| "No such service.".to_string())?;
        service.desired = "stopped".into();
        self.write_spec(&service)?;
        let engine = self.engine().await;
        if engine.kind == "docker" {
            let _ = docker::request("POST", &format!("/containers/{}/stop?t=2", container_name(id)), None).await;
        }
        self.process_down(id).await;
        self.append_log(id, &format!("stop {}", service.name));
        self.status(id)
            .await
            .ok_or_else(|| "Service disappeared after stop.".into())
    }

    pub async fn restart(&self, id: &str) -> Result<ServiceStatus, String> {
        self.stop(id).await?;
        self.start(id).await
    }

    pub async fn remove(&self, id: &str) -> Result<(), String> {
        let service = self.spec(id).ok_or_else(|| "No such service.".to_string())?;
        if service.catalog {
            return Err("Catalog services stay on the instance. Stop them instead.".into());
        }
        let _ = self.stop(id).await;
        let engine = self.engine().await;
        if engine.kind == "docker" {
            let _ = docker::request(
                "DELETE",
                &format!("/containers/{}?force=1", container_name(id)),
                None,
            )
            .await;
        }
        fs::remove_dir_all(self.root.join("services").join(id)).map_err(|err| err.to_string())?;
        Ok(())
    }

    pub async fn logs(&self, id: &str) -> Result<String, String> {
        if self.spec(id).is_none() {
            return Err("No such service.".into());
        }
        let engine = self.engine().await;
        if engine.kind == "docker" {
            if let Ok(bytes) = docker::request_bytes(
                "GET",
                &format!(
                    "/containers/{}/logs?stdout=1&stderr=1&tail=200&timestamps=0",
                    container_name(id)
                ),
            )
            .await
            {
                let text = docker::demux_logs(&bytes);
                if !text.trim().is_empty() {
                    return Ok(text);
                }
            }
        }
        let path = self.log_path(id);
        let text = fs::read_to_string(path).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let start = lines.len().saturating_sub(200);
        Ok(lines[start..].join("\n"))
    }

    pub async fn containers(&self) -> Result<Vec<ContainerRow>, String> {
        let engine = self.engine().await;
        if engine.kind != "docker" {
            return Ok(self
                .statuses()
                .await
                .into_iter()
                .map(|status| ContainerRow {
                    id: status.container.clone(),
                    name: status.service.id.clone(),
                    image: if status.engine == "process" {
                        "process".into()
                    } else {
                        status.service.image.clone()
                    },
                    state: status.state,
                    status: status.detail,
                    ports: status
                        .service
                        .ports
                        .iter()
                        .map(|port| format!("{}:{}", port.host, port.container))
                        .collect::<Vec<_>>()
                        .join(", "),
                })
                .collect());
        }
        let value = docker::request("GET", "/containers/json?all=1", None).await?;
        let mut rows = Vec::new();
        if let Some(list) = value.as_array() {
            for item in list {
                let names = item
                    .get("Names")
                    .and_then(Value::as_array)
                    .map(|names| {
                        names
                            .iter()
                            .filter_map(Value::as_str)
                            .map(|name| name.trim_start_matches('/').to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                let ports = item
                    .get("Ports")
                    .and_then(Value::as_array)
                    .map(|ports| {
                        ports
                            .iter()
                            .filter_map(|port| {
                                let private = port.get("PrivatePort").and_then(Value::as_u64)?;
                                let public = port.get("PublicPort").and_then(Value::as_u64);
                                Some(match public {
                                    Some(public) => format!("{public}:{private}"),
                                    None => private.to_string(),
                                })
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                rows.push(ContainerRow {
                    id: item
                        .get("Id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .chars()
                        .take(12)
                        .collect(),
                    name: names,
                    image: item
                        .get("Image")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    state: item
                        .get("State")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    status: item
                        .get("Status")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    ports,
                });
            }
        }
        Ok(rows)
    }

    pub async fn images(&self) -> Result<Vec<ImageRow>, String> {
        let engine = self.engine().await;
        if engine.kind != "docker" {
            return Ok(Vec::new());
        }
        let value = docker::request("GET", "/images/json", None).await?;
        let mut rows = Vec::new();
        if let Some(list) = value.as_array() {
            for item in list {
                let tags = item
                    .get("RepoTags")
                    .and_then(Value::as_array)
                    .map(|tags| {
                        tags.iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_else(|| "<none>".into());
                let size = item.get("Size").and_then(Value::as_u64).unwrap_or(0);
                rows.push(ImageRow {
                    id: item
                        .get("Id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim_start_matches("sha256:")
                        .chars()
                        .take(12)
                        .collect(),
                    tags,
                    size: format_size(size),
                });
            }
        }
        Ok(rows)
    }

    pub async fn volumes(&self) -> Result<Vec<VolumeRow>, String> {
        let engine = self.engine().await;
        if engine.kind != "docker" {
            let mut rows = Vec::new();
            for service in self.list_specs() {
                for volume in service.volumes {
                    rows.push(VolumeRow {
                        name: volume.name,
                        driver: "local".into(),
                        mount: self
                            .root
                            .join("volumes")
                            .join(&service.id)
                            .display()
                            .to_string(),
                    });
                }
            }
            return Ok(rows);
        }
        let value = docker::request("GET", "/volumes", None).await?;
        let mut rows = Vec::new();
        if let Some(list) = value.get("Volumes").and_then(Value::as_array) {
            for item in list {
                rows.push(VolumeRow {
                    name: item
                        .get("Name")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    driver: item
                        .get("Driver")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    mount: item
                        .get("Mountpoint")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                });
            }
        }
        Ok(rows)
    }

    pub async fn pull(&self, image: &str) -> Result<String, String> {
        let engine = self.engine().await;
        if engine.kind != "docker" {
            return Err("Pull needs the Docker engine.".into());
        }
        let image = image.trim();
        if image.is_empty() || image.contains(' ') {
            return Err("Image name is required.".into());
        }
        let (name, tag) = match image.rsplit_once(':') {
            Some((name, tag)) if !tag.contains('/') => (name, tag),
            _ => (image, "latest"),
        };
        docker::request_bytes(
            "POST",
            &format!("/images/create?fromImage={name}&tag={tag}"),
        )
        .await?;
        Ok(format!("pulled {name}:{tag}"))
    }

    async fn start_desired(&self) -> Result<(), String> {
        for service in self.list_specs() {
            if service.desired == "running" {
                if let Err(err) = self.start(&service.id).await {
                    self.append_log(&service.id, &format!("start failed: {err}"));
                }
            }
        }
        Ok(())
    }

    async fn status_of(&self, service: Service) -> ServiceStatus {
        let engine = self.engine().await;
        if engine.kind == "docker" {
            if let Ok(value) = docker::request(
                "GET",
                &format!("/containers/{}/json", container_name(&service.id)),
                None,
            )
            .await
            {
                let running = value
                    .pointer("/State/Running")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let status = value
                    .pointer("/State/Status")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown");
                let port = service.ports.first().map(|port| port.host).unwrap_or(0);
                let healthy = if running && port > 0 {
                    probe(port, &service.health).await
                } else {
                    running
                };
                return ServiceStatus {
                    state: if running { "running".into() } else { "stopped".into() },
                    detail: if running && !healthy {
                        format!("no answer on :{port}")
                    } else {
                        status.to_string()
                    },
                    engine: "docker".into(),
                    container: container_name(&service.id),
                    service,
                };
            }
        }
        let running = {
            let mut live = self.live.lock().await;
            if let Some(proc) = live.get_mut(&service.id) {
                matches!(proc.child.try_wait(), Ok(None))
            } else {
                false
            }
        };
        let port = service.ports.first().map(|port| port.host).unwrap_or(0);
        let healthy = if running && port > 0 {
            probe(port, &service.health).await
        } else {
            running
        };
        ServiceStatus {
            state: if running { "running".into() } else { "stopped".into() },
            detail: if running && !healthy {
                format!("no answer on :{port}")
            } else if running {
                format!("process :{port}")
            } else if service.desired == "running" {
                "wanted running".into()
            } else {
                "stopped".into()
            },
            engine: engine.kind,
            container: format!("proc-{}", service.id),
            service,
        }
    }

    async fn process_up(&self, service: &Service) -> Result<(), String> {
        self.process_down(&service.id).await;
        let port = service
            .ports
            .first()
            .map(|port| port.host)
            .ok_or_else(|| "Service has no port.".to_string())?;
        let data = self.root.join("services").join(&service.id).join("data");
        fs::create_dir_all(&data).map_err(|err| err.to_string())?;
        let log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.log_path(&service.id))
            .map_err(|err| err.to_string())?;
        let err_log = log.try_clone().map_err(|err| err.to_string())?;
        let mut command = if service.catalog || service.command.is_empty() {
            let mut command = Command::new(&self.exe);
            command.arg("--service").arg(&service.id);
            command
        } else {
            let mut command = Command::new(&service.command[0]);
            if service.command.len() > 1 {
                command.args(&service.command[1..]);
            }
            command
        };
        command
            .env("PORT", port.to_string())
            .env("PANEL_PORT", port.to_string())
            .env("LESSCLOUD_DATA", &data)
            .env("LESSCLOUD_SERVICE", &service.id)
            .env("PANEL_DIST", &self.dist)
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(err_log))
            .kill_on_drop(true);
        for (key, value) in &service.env {
            command.env(key, value);
        }
        let child = command.spawn().map_err(|err| err.to_string())?;
        self.live
            .lock()
            .await
            .insert(service.id.clone(), Live { child });
        if !wait_health(port, &service.health).await {
            self.append_log(&service.id, &format!("started, but nothing answered on :{port}"));
        }
        Ok(())
    }

    async fn process_down(&self, id: &str) {
        let mut live = self.live.lock().await;
        if let Some(mut proc) = live.remove(id) {
            let _ = proc.child.kill().await;
            let _ = proc.child.wait().await;
        }
    }

    async fn docker_up(&self, service: &Service) -> Result<(), String> {
        let name = container_name(&service.id);
        let _ = docker::request("POST", &format!("/containers/{name}/stop?t=2"), None).await;
        let _ = docker::request("DELETE", &format!("/containers/{name}?force=1"), None).await;
        for volume in &service.volumes {
            let _ = docker::request(
                "POST",
                "/volumes/create",
                Some(&json!({ "Name": volume.name })),
            )
            .await;
        }
        let mut env: Vec<String> = service
            .env
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect();
        env.push("PORT=8080".into());
        env.push("LESSCLOUD_BIND=0.0.0.0".into());
        env.push(format!("LESSCLOUD_SERVICE={}", service.id));
        for key in [
            "LESSCLOUD_DEV",
            "LESSCLOUD_LICENSE_ENFORCE",
            "LESSCLOUD_LICENSE_KEY",
            "KEYGEN_ACCOUNT_ID",
        ] {
            if let Ok(value) = std::env::var(key) {
                env.push(format!("{key}={value}"));
            }
        }
        env.push("LESSCLOUD_DATA=/data".into());
        let mut exposed = serde_json::Map::new();
        let mut bindings = serde_json::Map::new();
        for port in &service.ports {
            let key = format!("{}/tcp", port.container);
            exposed.insert(key.clone(), json!({}));
            bindings.insert(key, json!([{ "HostPort": port.host.to_string() }]));
        }
        let binds: Vec<String> = service
            .volumes
            .iter()
            .map(|volume| format!("{}:{}", volume.name, volume.target))
            .collect();
        let mut body = json!({
            "Image": service.image,
            "Env": env,
            "ExposedPorts": exposed,
            "Labels": { "lesscloud.service": service.id },
            "HostConfig": {
                "PortBindings": bindings,
                "Binds": binds,
                "RestartPolicy": { "Name": "unless-stopped" }
            }
        });
        if !service.command.is_empty() {
            body["Cmd"] = json!(service.command);
        } else if service.catalog {
            body["Cmd"] = json!(["panel", "--service", service.id]);
        }
        match docker::request("POST", &format!("/containers/create?name={name}"), Some(&body)).await {
            Ok(_) => {}
            Err(err) if err.contains("No such image") || err.contains("pull") => {
                self.pull(&service.image).await?;
                docker::request("POST", &format!("/containers/create?name={name}"), Some(&body)).await?;
            }
            Err(err) => return Err(err),
        }
        docker::request("POST", &format!("/containers/{name}/start"), None).await?;
        if let Some(port) = service.ports.first() {
            if !wait_health(port.host, &service.health).await {
                self.append_log(
                    &service.id,
                    &format!("started, but nothing answered on :{}", port.host),
                );
            }
        }
        Ok(())
    }

    pub fn compose(&self, id: &str) -> Result<String, String> {
        if self.spec(id).is_none() {
            return Err("No such service.".into());
        }
        fs::read_to_string(self.root.join("services").join(id).join("compose.yaml"))
            .map_err(|err| err.to_string())
    }

    fn remember_install(&self) -> std::io::Result<()> {
        let path = self.root.join("install");
        if path.is_file() {
            return Ok(());
        }
        fs::write(path, install_ids_from_env().join("\n"))
    }

    fn install_ids(&self) -> Vec<String> {
        let path = self.root.join("install");
        if let Ok(raw) = fs::read_to_string(path) {
            let ids: Vec<String> = raw
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect();
            if !ids.is_empty() {
                return ids;
            }
        }
        install_ids_from_env()
    }

    pub fn catalog_entry(id: &str) -> Option<(&'static str, &'static str, &'static str, u16)> {
        catalog_apps().into_iter().find(|item| item.0 == id)
    }

    pub async fn install(&self, id: &str) -> Result<ServiceStatus, String> {
        let Some((id, name, path, port)) = Self::catalog_entry(id) else {
            return Err("No such catalog app.".into());
        };
        if self.spec(id).is_none() {
            self.write_catalog(id, name, path, port)
                .map_err(|err| err.to_string())?;
        }
        let mut ids = self.install_ids();
        if !ids.iter().any(|item| item == id) {
            ids.push(id.to_string());
            fs::write(self.root.join("install"), ids.join("\n")).map_err(|err| err.to_string())?;
        }
        self.start(id).await
    }

    fn seed(&self) -> std::io::Result<()> {
        let wanted = self.install_ids();
        for (id, name, path, port) in catalog_apps() {
            if !wanted.iter().any(|item| item == id) || self.spec(id).is_some() {
                continue;
            }
            self.write_catalog(id, name, path, port)?;
        }
        Ok(())
    }

    fn write_catalog(&self, id: &str, name: &str, path: &str, port: u16) -> std::io::Result<()> {
            let image = std::env::var("LESSCLOUD_IMAGE").unwrap_or_else(|_| "lesscloud-panel:latest".into());
            let service = Service {
                id: id.into(),
                name: name.into(),
                image: image.clone(),
                command: vec!["panel".into(), "--service".into(), id.into()],
                env: BTreeMap::new(),
                ports: vec![PortMap {
                    host: port,
                    container: 8080,
                }],
                volumes: vec![VolumeMap {
                    name: format!("lesscloud-{id}"),
                    target: "/data".into(),
                }],
                health: "/up".into(),
                desired: "running".into(),
                catalog: true,
                path: path.into(),
            };
            self.write_spec(&service).map_err(std::io::Error::other)?;
            self.write_compose(&service).map_err(std::io::Error::other)?;
            Ok(())
    }

    fn migrate_legacy(&self) {
        let legacy = [
            ("lessorg", "org"),
            ("website-builder", "sites"),
            ("trainer", "trainer.json"),
            ("grid-synth", "songs"),
        ];
        for (id, name) in legacy {
            let from = self.root.join(name);
            let to = self.root.join("services").join(id).join("data").join(name);
            if from.exists() && !to.exists() {
                if let Some(parent) = to.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = copy_path(&from, &to);
            }
        }
    }

    fn write_spec(&self, service: &Service) -> Result<(), String> {
        let dir = self.root.join("services").join(&service.id);
        fs::create_dir_all(dir.join("data")).map_err(|err| err.to_string())?;
        fs::write(
            dir.join("service.json"),
            serde_json::to_vec_pretty(service).map_err(|err| err.to_string())?,
        )
        .map_err(|err| err.to_string())
    }

    fn write_compose(&self, service: &Service) -> Result<(), String> {
        let mut yaml = format!(
            "services:\n  {}:\n    image: {}\n    container_name: {}\n",
            service.id,
            service.image,
            container_name(&service.id)
        );
        if !service.command.is_empty() {
            yaml.push_str("    command:");
            for part in &service.command {
                yaml.push_str(&format!("\n      - {part}"));
            }
            yaml.push('\n');
        }
        if !service.ports.is_empty() {
            yaml.push_str("    ports:\n");
            for port in &service.ports {
                yaml.push_str(&format!("      - \"{}:{}\"\n", port.host, port.container));
            }
        }
        if !service.volumes.is_empty() {
            yaml.push_str("    volumes:\n");
            for volume in &service.volumes {
                yaml.push_str(&format!("      - {}:{}\n", volume.name, volume.target));
            }
        }
        if !service.env.is_empty() {
            yaml.push_str("    environment:\n");
            for (key, value) in &service.env {
                yaml.push_str(&format!("      - {key}={value}\n"));
            }
        }
        if !service.volumes.is_empty() {
            yaml.push_str("volumes:\n");
            for volume in &service.volumes {
                yaml.push_str(&format!("  {}:\n", volume.name));
            }
        }
        fs::write(
            self.root.join("services").join(&service.id).join("compose.yaml"),
            yaml,
        )
        .map_err(|err| err.to_string())
    }

    fn next_port(&self) -> u16 {
        let used: Vec<u16> = self
            .list_specs()
            .into_iter()
            .flat_map(|service| service.ports.into_iter().map(|port| port.host))
            .collect();
        let mut port = 9200;
        while used.contains(&port) {
            port += 1;
        }
        port
    }

    fn log_path(&self, id: &str) -> PathBuf {
        self.root.join("logs").join(format!("{id}.log"))
    }

    fn append_log(&self, id: &str, line: &str) {
        let path = self.log_path(id);
        if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
            use std::io::Write;
            let _ = writeln!(file, "{line}");
        }
    }
}

async fn detect_engine() -> EngineInfo {
    let socket = docker::socket_path();
    match docker::available().await {
        Ok(version) => EngineInfo {
            kind: "docker".into(),
            detail: format!("Docker {version}"),
            socket: socket.display().to_string(),
        },
        Err(err) => EngineInfo {
            kind: "process".into(),
            detail: format!("Docker is not available ({err}). Services run as supervised processes on this host."),
            socket: socket.display().to_string(),
        },
    }
}

async fn probe(port: u16, health: &str) -> bool {
    let path = if health.starts_with('/') {
        health.to_string()
    } else {
        format!("/{health}")
    };
    let url = format!("http://127.0.0.1:{port}{path}");
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(400))
        .build()
    else {
        return false;
    };
    matches!(client.get(&url).send().await, Ok(response) if response.status().is_success())
}

async fn wait_health(port: u16, health: &str) -> bool {
    for _ in 0..40 {
        if probe(port, health).await {
            return true;
        }
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    }
    false
}

fn path_belongs(path: &str, service: &Service) -> bool {
    match service.id.as_str() {
        "lessorg" => path.starts_with("/api/lessorg"),
        "website-builder" => path.starts_with("/api/sites") || path.starts_with("/preview/"),
        "trainer" => path.starts_with("/api/trainer"),
        "grid-synth" => path.starts_with("/api/songs"),
        _ => {
            !service.path.is_empty()
                && (path == service.path || path.starts_with(&format!("{}/", service.path)))
        }
    }
}

fn catalog_apps() -> [(&'static str, &'static str, &'static str, u16); 4] {
    [
        ("lessorg", "lessorg", "/lessorg", 9101),
        ("website-builder", "Northline", "/website-builder", 9102),
        ("trainer", "trainer", "/trainer", 9103),
        ("grid-synth", "grid-synth", "/grid-synth", 9104),
    ]
}

fn install_ids_from_env() -> Vec<String> {
    let raw = std::env::var("LESSCLOUD_INSTALL").unwrap_or_default();
    let raw = raw.trim();
    if raw.is_empty() || raw == "all" || raw == "suite" {
        return catalog_apps().iter().map(|item| item.0.to_string()).collect();
    }
    raw.split(',')
        .map(str::trim)
        .filter(|id| catalog_apps().iter().any(|item| item.0 == *id))
        .map(str::to_string)
        .collect()
}

fn container_name(id: &str) -> String {
    format!("lesscloud-{id}")
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() < 64
        && id
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

fn format_size(bytes: u64) -> String {
    if bytes > 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
    } else if bytes > 1_000_000 {
        format!("{:.1} MB", bytes as f64 / 1_000_000.0)
    } else {
        format!("{bytes} B")
    }
}

fn copy_path(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_path(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(from, to)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_ids_are_valid() {
        assert!(valid_id("website-builder"));
        assert!(!valid_id("Not Valid"));
    }

    #[tokio::test]
    async fn individual_install_then_adds_another_app() {
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("DOCKER_HOST", "/tmp/lesscloud-missing-docker.sock");
        fs::write(dir.path().join("install"), "grid-synth\n").unwrap();
        let runtime = Runtime::boot(
            dir.path().to_path_buf(),
            PathBuf::from("/bin/false"),
            PathBuf::from("dist"),
        )
        .await
        .unwrap();
        let ids: Vec<String> = runtime.list_specs().into_iter().map(|service| service.id).collect();
        assert_eq!(ids, vec!["grid-synth".to_string()]);
        runtime.install("lessorg").await.unwrap();
        let mut ids: Vec<String> = runtime.list_specs().into_iter().map(|service| service.id).collect();
        ids.sort();
        assert_eq!(ids, vec!["grid-synth".to_string(), "lessorg".to_string()]);
        let _ = runtime.stop("grid-synth").await;
        let _ = runtime.stop("lessorg").await;
    }
}
