use serde_json::Value;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

pub fn socket_path() -> PathBuf {
    if let Ok(host) = std::env::var("DOCKER_HOST") {
        if let Some(path) = host.strip_prefix("unix://") {
            return PathBuf::from(path);
        }
    }
    PathBuf::from("/var/run/docker.sock")
}

pub async fn available() -> Result<String, String> {
    let path = socket_path();
    if !path.exists() {
        return Err(format!("no docker socket at {}", path.display()));
    }
    let value = request("GET", "/version", None).await?;
    let version = value
        .get("Version")
        .and_then(Value::as_str)
        .unwrap_or("docker");
    Ok(version.to_string())
}

pub async fn request(method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
    let (status, bytes) = raw(method, path, body).await?;
    if status == 204 || bytes.is_empty() {
        if (200..300).contains(&status) {
            return Ok(Value::Null);
        }
    }
    let text = String::from_utf8_lossy(&bytes);
    if !(200..300).contains(&status) {
        let message = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|value| {
                value
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .unwrap_or_else(|| text.trim().to_string());
        return Err(if message.is_empty() {
            format!("docker {status}")
        } else {
            message
        });
    }
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(&text).map_err(|err| err.to_string())
}

pub async fn request_bytes(method: &str, path: &str) -> Result<Vec<u8>, String> {
    let (status, bytes) = raw(method, path, None).await?;
    if !(200..300).contains(&status) {
        return Err(format!("docker {status}"));
    }
    Ok(bytes)
}

async fn raw(method: &str, path: &str, body: Option<&Value>) -> Result<(u16, Vec<u8>), String> {
    let socket = socket_path();
    let mut stream = UnixStream::connect(&socket)
        .await
        .map_err(|err| format!("{}: {err}", socket.display()))?;
    let payload = body
        .map(|value| serde_json::to_vec(value).unwrap_or_default())
        .unwrap_or_default();
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: docker\r\nConnection: close\r\n"
    );
    if body.is_some() {
        request.push_str("Content-Type: application/json\r\n");
        request.push_str(&format!("Content-Length: {}\r\n", payload.len()));
    }
    request.push_str("\r\n");
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|err| err.to_string())?;
    if !payload.is_empty() {
        stream
            .write_all(&payload)
            .await
            .map_err(|err| err.to_string())?;
    }
    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .await
        .map_err(|err| err.to_string())?;
    parse_response(&buf)
}

pub fn parse_response(buf: &[u8]) -> Result<(u16, Vec<u8>), String> {
    let split = buf
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "docker response was truncated".to_string())?;
    let header = String::from_utf8_lossy(&buf[..split]);
    let mut lines = header.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| "docker response had no status".to_string())?;
    let mut chunked = false;
    let mut length = None;
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("transfer-encoding:") && lower.contains("chunked") {
            chunked = true;
        }
        if let Some(value) = lower.strip_prefix("content-length:") {
            length = value.trim().parse().ok();
        }
    }
    let body = &buf[split + 4..];
    let decoded = if chunked {
        decode_chunked(body)?
    } else if let Some(length) = length {
        body.get(..length).unwrap_or(body).to_vec()
    } else {
        body.to_vec()
    };
    Ok((status, decoded))
}

pub fn decode_chunked(body: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut rest = body;
    loop {
        let line_end = rest
            .windows(2)
            .position(|window| window == b"\r\n")
            .ok_or_else(|| "chunked body was truncated".to_string())?;
        let size_text = String::from_utf8_lossy(&rest[..line_end]);
        let size = usize::from_str_radix(size_text.trim().split(';').next().unwrap_or(""), 16)
            .map_err(|_| "chunk size was not hex".to_string())?;
        rest = &rest[line_end + 2..];
        if size == 0 {
            break;
        }
        if rest.len() < size {
            return Err("chunk was truncated".into());
        }
        out.extend_from_slice(&rest[..size]);
        rest = &rest[size..];
        if rest.starts_with(b"\r\n") {
            rest = &rest[2..];
        }
    }
    Ok(out)
}

pub fn demux_logs(bytes: &[u8]) -> String {
    if bytes.len() < 8 || !matches!(bytes[0], 0 | 1 | 2) {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let mut out = Vec::new();
    let mut rest = bytes;
    while rest.len() >= 8 {
        let size = u32::from_be_bytes([rest[4], rest[5], rest[6], rest[7]]) as usize;
        rest = &rest[8..];
        if rest.len() < size {
            out.extend_from_slice(rest);
            break;
        }
        out.extend_from_slice(&rest[..size]);
        rest = &rest[size..];
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn socket_exists(path: &Path) -> bool {
    path.exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_chunked_json() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\n{\"a\"\r\n3\r\n:1}\r\n0\r\n\r\n";
        let (status, body) = parse_response(raw).unwrap();
        assert_eq!(status, 200);
        assert_eq!(body, br#"{"a":1}"#);
    }

    #[test]
    fn strips_docker_log_frames() {
        let mut frame = vec![1, 0, 0, 0, 0, 0, 0, 5];
        frame.extend_from_slice(b"ready");
        assert_eq!(demux_logs(&frame), "ready");
    }
}
