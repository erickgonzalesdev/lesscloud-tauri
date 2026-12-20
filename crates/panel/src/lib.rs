use axum::extract::{Path, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use lesscloud_core::apps;
use lesscloud_core::host;
use lesscloud_core::license::{self, Status as LicenseStatus};
use lesscloud_core::sites::Draft;
use lesscloud_core::workshop::{self, Workshop};
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::path::Path as FsPath;

#[derive(Clone)]
pub struct AppState {
    pub license: LicenseStatus,
    pub dist: PathBuf,
    pub workshop: Arc<Workshop>,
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
        .route("/api/lessorg", get(outline))
        .route("/api/lessorg/nodes/:id", get(heading).put(save_heading))
        .route("/api/lessorg/nodes", post(create_heading))
        .route("/api/sites", get(list_sites).post(create_site))
        .route("/api/sites/:id", get(show_site).put(save_site))
        .route("/preview/:id", get(preview_home))
        .route("/preview/:id/", get(preview_home))
        .route("/preview/:id/:page", get(preview_page))
        .route("/preview/:id/:page/", get(preview_page))
        .route("/api/songs", get(list_songs).post(create_song))
        .route("/api/songs/:id", get(show_song).put(save_song))
        .route("/api/trainer/progress", get(read_progress).put(save_progress))
        .fallback(spa)
        .with_state(Arc::new(state))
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
    let workshop = Workshop::open(data, workshop::org_seed().as_deref()).map_err(std::io::Error::other)?;
    let state = AppState {
        license,
        dist,
        workshop: Arc::new(workshop),
    };
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router(state)).await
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
    let apps = apps::probe_all().await;
    let running = apps.iter().filter(|app| app.state == "running").count();
    Json(Overview {
        host: host::read(),
        running,
        known: apps.len(),
        mounts: host::mounts().len(),
        interfaces: host::interfaces().len(),
    })
    .into_response()
}

async fn app_list(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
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
        Ok(Some(site)) => Json(site).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::UNPROCESSABLE_ENTITY, err).into_response(),
    }
}

async fn preview_home(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    preview(&state, &id, "")
}

async fn preview_page(
    State(state): State<Arc<AppState>>,
    Path((id, page)): Path<(String, String)>,
) -> Response {
    preview(&state, &id, page.trim_end_matches('/'))
}

fn preview(state: &AppState, id: &str, page: &str) -> Response {
    if let Some(blocked) = blocked(state) {
        return blocked;
    }
    match state.workshop.sites.preview(id, page) {
        Ok(Some(html)) => ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], html).into_response(),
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
