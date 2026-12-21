use axum::body::Body;
use axum::http::{Request, StatusCode};
use lesscloud_core::license::Status;
use lesscloud_core::workshop::Workshop;
use panel::{router, AppState};
use std::sync::Arc;
use tower::ServiceExt;

fn state() -> AppState {
    let dir = tempfile::tempdir().unwrap();
    let workshop = Workshop::open(dir.path().to_path_buf(), None).unwrap();
    std::mem::forget(dir);
    AppState {
        license: Status {
            enforced: false,
            allowed: true,
            mode: "development".into(),
            detail: "bypass".into(),
        },
        dist: std::path::PathBuf::from("dist"),
        workshop: Arc::new(workshop),
        host: None,
        service: None,
    }
}

async fn get(path: &str) -> (StatusCode, String) {
    let response = router(state())
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn health_and_host_pages() {
    let (status, body) = get("/up").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "ok");

    let (status, body) = get("/api/overview").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("hostname"));
    assert!(body.contains("known"));
    assert!(body.contains("cpu_pct"));
    assert!(body.contains("links"));

    let (status, body) = get("/api/storage").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("\"path\":\"/\"") || body.contains("\"path\": \"/\""));

    let (status, body) = get("/api/network").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("lo"));
}

#[tokio::test]
async fn app_path_serves_the_panel_shell() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>lesscloud</html>").unwrap();
    let mut state = state();
    state.dist = dir.path().to_path_buf();
    let page = panel::router(state)
        .oneshot(Request::builder().uri("/grid-synth").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(page.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("lesscloud"));
}

#[tokio::test]
async fn catalog_process_serves_its_app_page() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>grid-synth</html>").unwrap();
    let mut state = state();
    state.dist = dir.path().to_path_buf();
    state.service = Some("grid-synth".into());
    let page = panel::service_router(state.clone(), "grid-synth")
        .oneshot(Request::builder().uri("/grid-synth").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(page.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("grid-synth"));

    let host = panel::service_router(state, "grid-synth")
        .oneshot(Request::builder().uri("/api/host").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(host.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(host.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("grid-synth"));
}

#[tokio::test]
async fn client_routes_serve_the_app_shell() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>lesscloud</html>").unwrap();
    std::fs::create_dir(dir.path().join("assets")).unwrap();
    std::fs::write(dir.path().join("assets/app.js"), "console.log(1)").unwrap();
    let mut state = state();
    state.dist = dir.path().to_path_buf();

    let page = panel::router(state.clone())
        .oneshot(Request::builder().uri("/apps").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(page.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("lesscloud"));

    let asset = panel::router(state)
        .oneshot(
            Request::builder()
                .uri("/assets/app.js")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(asset.status(), StatusCode::OK);
    assert_eq!(
        asset.headers().get("content-type").unwrap(),
        "text/javascript; charset=utf-8"
    );
}

#[tokio::test]
async fn missing_app_is_not_found() {
    let (status, body) = get("/api/apps/Not_Valid").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!body.contains("<html"));
    let (status, body) = get("/api/apps/missing").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!body.contains("<html"));

    let (status, body) = get("/api/apps/lessorg").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("lessorg"));
    assert!(!body.contains("<html"));
}
