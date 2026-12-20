use axum::extract::{Path, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use lesscloud_core::apps;
use lesscloud_core::host;
use lesscloud_core::license::{self, Status as LicenseStatus};
use serde::Serialize;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::path::Path as FsPath;

#[derive(Clone)]
pub struct AppState {
    pub license: LicenseStatus,
    pub dist: PathBuf,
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
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

pub async fn serve(addr: SocketAddr, dist: PathBuf) -> std::io::Result<()> {
    let license = license::check().await;
    let state = AppState { license, dist };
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
