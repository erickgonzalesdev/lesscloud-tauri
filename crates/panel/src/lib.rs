use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use lesscloud_core::apps;
use lesscloud_core::host;
use lesscloud_core::license::{self, Status as LicenseStatus};
use lesscloud_core::runtime::{Runtime, Service};
use lesscloud_core::sites::Draft;
use lesscloud_core::workshop::{self, Workshop};
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::path::Path as FsPath;

#[derive(Clone)]
pub struct AppState {
    pub license: LicenseStatus,
    pub dist: PathBuf,
    pub workshop: Arc<Workshop>,
    pub host: Option<Arc<Runtime>>,
    pub service: Option<String>,
}

#[derive(Serialize)]
struct Overview {
    host: host::Snapshot,
    running: usize,
    known: usize,
    mounts: usize,
    interfaces: usize,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/up", get(health))
        .route("/api/license", get(license_status))
        .route("/api/overview", get(overview))
        .route("/api/apps", get(app_list))
        .route("/api/apps/:id", get(app_show))
        .route("/api/storage", get(storage))
        .route("/api/network", get(network))
        .route("/api/engine", get(engine_info))
        .route("/api/services", get(service_list).post(service_deploy))
        .route("/api/services/:id", get(service_show).delete(service_remove))
        .route("/api/services/:id/start", post(service_start))
        .route("/api/services/:id/stop", post(service_stop))
        .route("/api/services/:id/restart", post(service_restart))
        .route("/api/services/:id/logs", get(service_logs))
        .route("/api/services/:id/compose", get(service_compose))
        .route("/api/services/:id/launch", get(service_launch))
        .route("/api/services/install", post(service_install))
        .route("/api/host", get(host_kind))
        .route("/api/containers", get(container_list))
        .route("/api/images", get(image_list))
        .route("/api/images/pull", post(image_pull))
        .route("/api/volumes", get(volume_list))
        .route("/api/lessorg", get(outline))
        .route("/api/lessorg/nodes/:id", get(heading).put(save_heading))
        .route("/api/lessorg/nodes", post(create_heading))
        .route("/api/sites", get(list_sites).post(create_site))
        .route("/api/sites/:id", get(show_site).put(save_site))
        .route("/api/sites/:id/files", get(site_files))
        .route("/api/sites/:id/file", get(site_file).put(save_site_file))
        .route("/api/sites/:id/build", post(build_site))
        .route("/preview/:id", get(preview_home))
        .route("/preview/:id/", get(preview_home))
        .route("/preview/:id/*path", get(preview_file))
        .route("/api/songs", get(list_songs).post(create_song))
        .route("/api/songs/:id", get(show_song).put(save_song))
        .route("/api/trainer/progress", get(read_progress).put(save_progress))
        .fallback(spa)
        .layer(middleware::from_fn_with_state(Arc::new(state.clone()), proxy_service))
        .with_state(Arc::new(state))
}

pub fn service_router(state: AppState, service: &str) -> Router {
    let router = Router::new()
        .route("/up", get(health))
        .route("/api/license", get(license_status))
        .route("/api/host", get(service_host));
    let router = match service {
        "lessorg" => router
            .route("/api/lessorg", get(outline))
            .route("/api/lessorg/nodes/:id", get(heading).put(save_heading))
            .route("/api/lessorg/nodes", post(create_heading)),
        "website-builder" => router
            .route("/api/sites", get(list_sites).post(create_site))
            .route("/api/sites/:id", get(show_site).put(save_site))
            .route("/api/sites/:id/files", get(site_files))
            .route("/api/sites/:id/file", get(site_file).put(save_site_file))
            .route("/api/sites/:id/build", post(build_site))
            .route("/preview/:id", get(preview_home))
            .route("/preview/:id/", get(preview_home))
            .route("/preview/:id/*path", get(preview_file)),
        "trainer" => router.route("/api/trainer/progress", get(read_progress).put(save_progress)),
        "grid-synth" => router
            .route("/api/songs", get(list_songs).post(create_song))
            .route("/api/songs/:id", get(show_song).put(save_song)),
        _ => router,
    };
    router
        .fallback(service_spa)
        .with_state(Arc::new(AppState {
        license: state.license,
        dist: state.dist,
        workshop: state.workshop,
        host: None,
        service: Some(service.to_string()),
    }))
}

async fn host_kind() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "kind": "panel" }))
}

async fn service_host(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let id = state.service.clone().unwrap_or_default();
    let path = lesscloud_core::runtime::Runtime::catalog_entry(&id)
        .map(|item| item.2)
        .unwrap_or("/");
    Json(serde_json::json!({ "kind": "app", "id": id, "path": path }))
}

async fn service_spa(State(state): State<Arc<AppState>>, uri: Uri) -> Response {
    if uri.path().starts_with("/api/") {
        return (StatusCode::NOT_FOUND, "That API is not in this app.").into_response();
    }
    spa(State(state), uri).await
}

async fn spa(State(state): State<Arc<AppState>>, uri: Uri) -> Response {
    let requested = uri.path().trim_start_matches('/');
    if safe_asset(requested) {
        let file = state.dist.join(requested);
        if file.is_file() {
            return file_response(&file);
        }
    }
    file_response(&state.dist.join("index.html"))
}

fn safe_asset(path: &str) -> bool {
    !path.is_empty()
        && !path.contains("..")
        && !path.starts_with('/')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn file_response(path: &FsPath) -> Response {
    match std::fs::read(path) {
        Ok(bytes) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, content_type(path))],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

fn content_type(path: &FsPath) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("css") => "text/css; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("ico") => "image/x-icon",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        _ => "application/octet-stream",
    }
}

pub async fn serve(addr: SocketAddr, dist: PathBuf) -> std::io::Result<()> {
    let license = license::check().await;
    let data = workshop::data_dir("LESSCLOUD_DATA", PathBuf::from("storage/data"));
    let exe = std::env::current_exe()?;
    let host = Runtime::boot(data.clone(), exe, dist.clone()).await?;
    let workshop = Workshop::open(data, workshop::org_seed().as_deref()).map_err(std::io::Error::other)?;
    let state = AppState {
        license,
        dist,
        workshop: Arc::new(workshop),
        host: Some(host),
        service: None,
    };
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router(state)).await
}

pub async fn serve_service(addr: SocketAddr, dist: PathBuf, service: String) -> std::io::Result<()> {
    let license = license::check().await;
    let data = workshop::data_dir("LESSCLOUD_DATA", PathBuf::from("storage/data"));
    let workshop = Workshop::open(data, workshop::org_seed().as_deref()).map_err(std::io::Error::other)?;
    let state = AppState {
        license,
        dist,
        workshop: Arc::new(workshop),
        host: None,
        service: Some(service.clone()),
    };
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, service_router(state, &service)).await
}

pub fn service_addr() -> SocketAddr {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    // A published container port reaches the container interface, not loopback.
    // Supervised host processes stay on loopback; the panel proxies to them there.
    let bind_all = std::env::var("LESSCLOUD_BIND").ok().as_deref() == Some("0.0.0.0")
        || std::path::Path::new("/.dockerenv").exists();
    if bind_all {
        SocketAddr::from(([0, 0, 0, 0], port))
    } else {
        SocketAddr::from(([127, 0, 0, 1], port))
    }
}

pub fn default_dist() -> PathBuf {
    if let Ok(path) = std::env::var("PANEL_DIST") {
        return PathBuf::from(path);
    }
    let candidates = [PathBuf::from("dist"), PathBuf::from("../dist")];
    candidates
        .into_iter()
        .find(|path| path.join("index.html").is_file())
        .unwrap_or_else(|| PathBuf::from("dist"))
}

pub fn bind_addr() -> SocketAddr {
    if let Ok(port) = std::env::var("PORT") {
        let port = port.parse().unwrap_or(8080);
        return SocketAddr::from(([0, 0, 0, 0], port));
    }
    let port = std::env::var("PANEL_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    SocketAddr::from(([127, 0, 0, 1], port))
}

async fn health(State(state): State<Arc<AppState>>) -> Response {
    if state.license.allowed {
        (StatusCode::OK, "ok").into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, state.license.detail.clone()).into_response()
    }
}

async fn license_status(State(state): State<Arc<AppState>>) -> Json<LicenseStatus> {
    Json(state.license.clone())
}

async fn overview(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let (running, known) = if let Some(runtime) = &state.host {
        let services = runtime.statuses().await;
        (
            services.iter().filter(|service| service.state == "running").count(),
            services.len(),
        )
    } else {
        let apps = apps::probe_all().await;
        (
            apps.iter().filter(|app| app.state == "running").count(),
            apps.len(),
        )
    };
    Json(Overview {
        host: host::read(),
        running,
        known,
        mounts: host::mounts().len(),
        interfaces: host::interfaces().len(),
    })
    .into_response()
}

async fn app_list(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    if let Some(runtime) = &state.host {
        let services = runtime.statuses().await;
        let apps: Vec<apps::Status> = services
            .into_iter()
            .map(|service| apps::Status {
                id: service.service.id.clone(),
                name: service.service.name.clone(),
                url: if service.service.path.is_empty() {
                    format!("/apps/{}", service.service.id)
                } else {
                    service.service.path.clone()
                },
                health: service.service.health.clone(),
                state: service.state,
                detail: service.detail,
                check: service.engine,
            })
            .collect();
        return Json(apps).into_response();
    }
    Json(apps::probe_all().await).into_response()
}

async fn app_show(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    if !apps::valid_id(&id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(app) = apps::find(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    Json(apps::probe(&app).await).into_response()
}

async fn storage(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    Json(host::mounts()).into_response()
}

async fn network(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    Json(host::interfaces()).into_response()
}

#[derive(Deserialize)]
struct HeadingWrite {
    source: String,
    #[serde(default)]
    parent: String,
}

async fn outline(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.outline() {
        Ok(outline) => Json(outline).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn heading(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.heading(&id) {
        Ok(Some((heading, _))) => Json(heading).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, err).into_response(),
    }
}

async fn save_heading(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<HeadingWrite>,
) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.org.update(&id, &body.source) {
        Ok(()) => match state.workshop.heading(&id) {
            Ok(Some((heading, _))) => Json(heading).into_response(),
            _ => StatusCode::NOT_FOUND.into_response(),
        },
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn create_heading(State(state): State<Arc<AppState>>, Json(body): Json<HeadingWrite>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let parent = if body.parent.is_empty() {
        None
    } else {
        Some(body.parent.as_str())
    };
    match state.workshop.org.insert(parent, &body.source) {
        Ok(id) => match state.workshop.heading(&id) {
            Ok(Some((heading, _))) => (StatusCode::CREATED, Json(heading)).into_response(),
            _ => StatusCode::CREATED.into_response(),
        },
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn list_sites(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.sites.list() {
        Ok(sites) => Json(sites).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn create_site(State(state): State<Arc<AppState>>, Json(draft): Json<Draft>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.sites.create(&draft) {
        Ok(site) => (StatusCode::CREATED, Json(site)).into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn show_site(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.sites.get(&id) {
        Ok(Some(site)) => Json(site).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn save_site(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(site): Json<lesscloud_core::sites::Site>,
) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.sites.save(&id, site) {
        Ok(Some(_)) => match state.workshop.sites.build(&id) {
            Ok(site) => Json(site).into_response(),
            Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
        },
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn build_site(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.sites.build(&id) {
        Ok(site) => Json(site).into_response(),
        Err(err) if err == "Unknown site." => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn preview_home(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    preview(&state, &id, "")
}

async fn preview_file(
    State(state): State<Arc<AppState>>,
    Path((id, path)): Path<(String, String)>,
) -> Response {
    preview(&state, &id, &path)
}

fn preview(state: &AppState, id: &str, page: &str) -> Response {
    if let Some(blocked) = blocked(state) {
        return blocked;
    }
    match state.workshop.sites.preview(id, page) {
        Ok(Some(file)) => (
            [(header::CONTENT_TYPE, file.content_type)],
            file.body,
        )
            .into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn list_songs(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.songs.list() {
        Ok(songs) => Json(songs).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn create_song(State(state): State<Arc<AppState>>, Json(song): Json<Value>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let name = song
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("untitled")
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect::<String>();
    let id = if name.trim_matches('-').is_empty() {
        "untitled".to_string()
    } else {
        name.trim_matches('-').to_string()
    };
    match state.workshop.songs.save(&id, song) {
        Ok(song) => (StatusCode::CREATED, Json(serde_json::json!({ "id": id, "song": song }))).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn show_song(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.songs.get(&id) {
        Ok(Some(song)) => Json(song).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn save_song(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(song): Json<Value>,
) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.songs.save(&id, song) {
        Ok(song) => Json(song).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn read_progress(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.progress.read() {
        Ok(value) => Json(value).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn save_progress(State(state): State<Arc<AppState>>, Json(value): Json<Value>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.progress.write(value) {
        Ok(value) => Json(value).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

#[derive(Deserialize)]
struct FileQuery {
    path: String,
}

#[derive(Deserialize)]
struct FileWrite {
    path: String,
    body: String,
}

#[derive(Deserialize)]
struct DeployBody {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    image: String,
    #[serde(default)]
    command: String,
    #[serde(default)]
    port: u16,
    #[serde(default)]
    container_port: u16,
    #[serde(default)]
    health: String,
    #[serde(default)]
    volume: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    env: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct PullBody {
    image: String,
}

async fn site_files(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.sites.files(&id) {
        Ok(files) => Json(files).into_response(),
        Err(err) => (StatusCode::NOT_FOUND, err).into_response(),
    }
}

async fn site_file(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<FileQuery>,
) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.sites.read_file(&id, &query.path) {
        Ok(Some(body)) => Json(serde_json::json!({ "path": query.path, "body": body })).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, err).into_response(),
    }
}

async fn save_site_file(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<FileWrite>,
) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.workshop.sites.write_file(&id, &body.path, &body.body) {
        Ok(Some(site)) => Json(site).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

fn runtime(state: &AppState) -> Result<&Arc<Runtime>, Response> {
    state.host.as_ref().ok_or_else(|| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "The service host is not running.",
        )
            .into_response()
    })
}

async fn engine_info(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    Json(runtime.engine().await).into_response()
}

async fn service_list(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    Json(runtime.statuses().await).into_response()
}

async fn service_show(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.status(&id).await {
        Some(status) => Json(status).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn service_deploy(State(state): State<Arc<AppState>>, Json(body): Json<DeployBody>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    let command = body
        .command
        .split_whitespace()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let mut ports = Vec::new();
    if body.port > 0 {
        ports.push(lesscloud_core::runtime::PortMap {
            host: body.port,
            container: if body.container_port == 0 { 8080 } else { body.container_port },
        });
    }
    let mut volumes = Vec::new();
    if !body.volume.trim().is_empty() {
        volumes.push(lesscloud_core::runtime::VolumeMap {
            name: body.volume.trim().to_string(),
            target: "/data".into(),
        });
    }
    let service = Service {
        id: body.id.trim().to_string(),
        name: body.name,
        image: if body.image.trim().is_empty() {
            "lesscloud-panel:latest".into()
        } else {
            body.image
        },
        command,
        env: body.env,
        ports,
        volumes,
        health: if body.health.trim().is_empty() {
            "/up".into()
        } else {
            body.health
        },
        desired: "running".into(),
        catalog: false,
        path: body.path,
    };
    match runtime.deploy(service).await {
        Ok(status) => (StatusCode::CREATED, Json(status)).into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn service_start(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    service_action(state, id, "start").await
}

async fn service_stop(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    service_action(state, id, "stop").await
}

async fn service_restart(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    service_action(state, id, "restart").await
}

#[derive(Deserialize)]
struct InstallBody {
    id: String,
}

async fn service_install(State(state): State<Arc<AppState>>, Json(body): Json<InstallBody>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.install(body.id.trim()).await {
        Ok(status) => (StatusCode::CREATED, Json(status)).into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn service_launch(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    request: Request,
) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    let Some(status) = runtime.status(&id).await else {
        return (StatusCode::NOT_FOUND, "No such service.").into_response();
    };
    if status.state != "running" {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("{} is stopped", status.service.name),
        )
            .into_response();
    }
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("127.0.0.1");
    let hostname = host.split(':').next().unwrap_or(host);
    let port = status.service.ports.first().map(|port| port.host).unwrap_or(0);
    let app_path = if status.service.path.is_empty() {
        "/".to_string()
    } else {
        status.service.path.clone()
    };
    let url = if local_host(hostname) && port > 0 {
        format!("http://{hostname}:{port}{app_path}")
    } else {
        format!("/launch/{id}")
    };
    Json(serde_json::json!({ "url": url })).into_response()
}

fn local_host(hostname: &str) -> bool {
    hostname == "localhost"
        || hostname == "127.0.0.1"
        || hostname == "::1"
        || hostname.starts_with("10.")
        || hostname.starts_with("192.168.")
        || hostname.starts_with("172.")
}

async fn service_action(state: Arc<AppState>, id: String, action: &str) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    let result = match action {
        "start" => runtime.start(&id).await,
        "stop" => runtime.stop(&id).await,
        _ => runtime.restart(&id).await,
    };
    match result {
        Ok(status) => Json(status).into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn service_remove(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.remove(&id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn service_logs(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.logs(&id).await {
        Ok(logs) => Json(serde_json::json!({ "logs": logs })).into_response(),
        Err(err) => (StatusCode::NOT_FOUND, err).into_response(),
    }
}

async fn service_compose(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.compose(&id) {
        Ok(compose) => Json(serde_json::json!({ "compose": compose })).into_response(),
        Err(err) => (StatusCode::NOT_FOUND, err).into_response(),
    }
}

async fn container_list(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.containers().await {
        Ok(rows) => Json(rows).into_response(),
        Err(err) => (StatusCode::BAD_GATEWAY, err).into_response(),
    }
}

async fn image_list(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.images().await {
        Ok(rows) => Json(rows).into_response(),
        Err(err) => (StatusCode::BAD_GATEWAY, err).into_response(),
    }
}

async fn image_pull(State(state): State<Arc<AppState>>, Json(body): Json<PullBody>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.pull(&body.image).await {
        Ok(detail) => Json(serde_json::json!({ "detail": detail })).into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn volume_list(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    let runtime = match runtime(&state) {
        Ok(runtime) => runtime,
        Err(response) => return response,
    };
    match runtime.volumes().await {
        Ok(rows) => Json(rows).into_response(),
        Err(err) => (StatusCode::BAD_GATEWAY, err).into_response(),
    }
}

async fn launch_page(runtime: &Runtime, id: &str, path: &str, request: Request) -> Response {
    let Some(status) = runtime.status(id).await else {
        return (StatusCode::NOT_FOUND, "No such service.").into_response();
    };
    if status.state != "running" {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("{} is stopped", status.service.name),
        )
            .into_response();
    }
    let Some(base) = runtime.upstream(id).await else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("{} is stopped", status.service.name),
        )
            .into_response();
    };
    let suffix = path.strip_prefix(&format!("/launch/{id}")).unwrap_or("");
    let target = if suffix.starts_with("/assets/") || suffix == "/favicon.svg" {
        suffix.to_string()
    } else if status.service.catalog {
        let root = if status.service.path.is_empty() {
            "/"
        } else {
            status.service.path.as_str()
        };
        if suffix.is_empty() || suffix == "/" {
            root.to_string()
        } else {
            format!("{root}{suffix}")
        }
    } else if suffix.is_empty() {
        "/".to_string()
    } else {
        suffix.to_string()
    };
    let query = request
        .uri()
        .query()
        .map(|query| format!("?{query}"))
        .unwrap_or_default();
    let url = format!("{base}{target}{query}");
    match reqwest::Client::new().get(url).send().await {
        Ok(response) => {
            let status = StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or("application/octet-stream")
                .to_string();
            let body = rewrite_launch_assets(id, &content_type, response.bytes().await.unwrap_or_default());
            (status, [(header::CONTENT_TYPE, content_type)], Body::from(body)).into_response()
        }
        Err(_) => (StatusCode::BAD_GATEWAY, format!("{id} did not answer")).into_response(),
    }
}

fn rewrite_launch_assets(id: &str, content_type: &str, body: axum::body::Bytes) -> Vec<u8> {
    if !(content_type.contains("text/html") || content_type.contains("text/css")) {
        return body.to_vec();
    }
    let text = String::from_utf8_lossy(&body);
    text.replace("/assets/", &format!("/launch/{id}/assets/"))
        .replace("/favicon.svg", &format!("/launch/{id}/favicon.svg"))
        .into_bytes()
}

async fn proxy_service(State(state): State<Arc<AppState>>, request: Request, next: Next) -> Response {
    let Some(runtime) = state.host.as_ref() else {
        return next.run(request).await;
    };
    if !state.license.allowed {
        return next.run(request).await;
    }
    let path = request.uri().path().to_string();
    if let Some(rest) = path.strip_prefix("/launch/") {
        let id = rest.split('/').next().unwrap_or("").to_string();
        return launch_page(runtime, &id, &path, request).await;
    }
    let Some(id) = runtime.service_for_path(&path) else {
        return next.run(request).await;
    };
    let Some(base) = runtime.upstream(&id).await else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "error": format!("{id} is stopped") })),
        )
            .into_response();
    };
    let query = request
        .uri()
        .query()
        .map(|query| format!("?{query}"))
        .unwrap_or_default();
    let url = format!("{base}{path}{query}");
    let method = request.method().clone();
    let content_type = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let bytes = match axum::body::to_bytes(request.into_body(), 8 * 1024 * 1024).await {
        Ok(bytes) => bytes,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    let client = reqwest::Client::new();
    let mut builder = client.request(method, url);
    if let Some(content_type) = content_type {
        builder = builder.header(reqwest::header::CONTENT_TYPE, content_type);
    }
    if !bytes.is_empty() {
        builder = builder.body(bytes);
    }
    match builder.send().await {
        Ok(response) => {
            let status = StatusCode::from_u16(response.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or("application/octet-stream")
                .to_string();
            let body = response.bytes().await.unwrap_or_default();
            (
                status,
                [(header::CONTENT_TYPE, content_type)],
                Body::from(body),
            )
                .into_response()
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": format!("{id} did not answer") })),
        )
            .into_response(),
    }
}

fn blocked(state: &AppState) -> Option<Response> {
    if state.license.allowed {
        None
    } else {
        Some(
            (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({ "error": state.license.detail })),
            )
                .into_response(),
        )
    }
}
