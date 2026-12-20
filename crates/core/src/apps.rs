use serde::{Deserialize, Serialize};
use std::fs;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct App {
    pub id: String,
    pub name: String,
    pub url: String,
    pub health: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub id: String,
    pub name: String,
    pub url: String,
    pub health: String,
    pub state: String,
    pub detail: String,
    pub check: String,
}

fn defaults() -> Vec<App> {
    vec![
        app("lessorg", "lessorg", "/lessorg", "/lessorg"),
        app("website-builder", "Northline", "/website-builder", "/website-builder"),
        app("trainer", "trainer", "/trainer", "/trainer"),
        app("grid-synth", "grid-synth", "/grid-synth", "/grid-synth"),
    ]
}

fn app(id: &str, name: &str, url: &str, health: &str) -> App {
    App {
        id: id.to_string(),
        name: name.to_string(),
        url: url.to_string(),
        health: health.to_string(),
    }
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

pub fn list() -> Vec<App> {
    let path = std::env::var("APPS_FILE").unwrap_or_else(|_| "storage/apps.json".to_string());
    let Ok(raw) = fs::read_to_string(path) else {
        return defaults();
    };
    let Ok(parsed) = serde_json::from_str::<Vec<App>>(&raw) else {
        return defaults();
    };
    let mut out = Vec::new();
    for mut item in parsed {
        if item.id.is_empty() || item.url.is_empty() || !valid_id(&item.id) {
            continue;
        }
        if item.name.is_empty() {
            item.name = item.id.clone();
        }
        if item.health.is_empty() {
            item.health = "/".to_string();
        }
        out.push(item);
    }
    if out.is_empty() {
        defaults()
    } else {
        out
    }
}

pub fn find(id: &str) -> Option<App> {
    list().into_iter().find(|item| item.id == id)
}

pub async fn probe_all() -> Vec<Status> {
    let mut out = Vec::new();
    for item in list() {
        out.push(probe(&item).await);
    }
    out
}

pub async fn probe(item: &App) -> Status {
    if item.url.starts_with('/') {
        return Status {
            id: item.id.clone(),
            name: item.name.clone(),
            url: item.url.clone(),
            health: item.health.clone(),
            state: "running".to_string(),
            detail: "hosted".to_string(),
            check: item.url.clone(),
        };
    }
    let check = health_url(item);
    let mut status = Status {
        id: item.id.clone(),
        name: item.name.clone(),
        url: item.url.clone(),
        health: item.health.clone(),
        state: "down".to_string(),
        detail: String::new(),
        check: check.clone(),
    };
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_millis(800))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
    {
        Ok(client) => client,
        Err(_) => {
            status.detail = "bad address".to_string();
            return status;
        }
    };
    match client.get(&check).send().await {
        Ok(response) => {
            let code = response.status();
            status.detail = code
                .canonical_reason()
                .map(|reason| format!("{} {reason}", code.as_u16()))
                .unwrap_or_else(|| code.as_u16().to_string());
            if code.is_success() || code.is_redirection() {
                status.state = "running".to_string();
            }
        }
        Err(err) if err.is_builder() => status.detail = "bad address".to_string(),
        Err(_) => status.detail = "no answer".to_string(),
    }
    status
}

pub fn health_url(item: &App) -> String {
    let Ok(mut base) = reqwest::Url::parse(&item.url) else {
        return item.url.clone();
    };
    let path = if item.health.starts_with('/') {
        item.health.clone()
    } else {
        format!("/{}", item.health)
    };
    base.set_path(&path);
    base.set_query(None);
    base.set_fragment(None);
    base.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn serve(status: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0_u8; 1024];
                let _ = stream.read(&mut buf);
                let body = "ok";
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        format!("http://{addr}")
    }

    #[test]
    fn rejects_bad_ids() {
        assert!(valid_id("lessorg"));
        assert!(!valid_id("Not_Valid"));
        assert!(!valid_id(""));
    }

    #[tokio::test]
    async fn probes_running_and_down() {
        let up = serve("200 OK");
        let down = serve("503 Service Unavailable");
        let running = probe(&app("probe", "probe", &up, "/up")).await;
        let silent = probe(&app("silent", "silent", &down, "/up")).await;
        assert_eq!(running.state, "running");
        assert_eq!(silent.state, "down");
    }
}
