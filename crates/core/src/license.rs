use serde::Serialize;
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub enforced: bool,
    pub allowed: bool,
    pub mode: String,
    pub detail: String,
}

pub fn development_bypass() -> bool {
    if env_flag("LESSCLOUD_LICENSE_ENFORCE") {
        return false;
    }
    cfg!(debug_assertions) || env_flag("LESSCLOUD_DEV") || std::env::var("LESSCLOUD_SERVICE").is_ok()
}

pub async fn check() -> Status {
    if development_bypass() {
        return Status {
            enforced: false,
            allowed: true,
            mode: "development".to_string(),
            detail: "License check is bypassed for development.".to_string(),
        };
    }
    let key = std::env::var("LESSCLOUD_LICENSE_KEY").unwrap_or_default();
    let account = std::env::var("KEYGEN_ACCOUNT_ID").unwrap_or_default();
    if key.is_empty() || account.is_empty() {
        return Status {
            enforced: true,
            allowed: false,
            mode: "missing".to_string(),
            detail: "A license key and Keygen account are required.".to_string(),
        };
    }
    match validate(&account, &key).await {
        Ok(true) => Status {
            enforced: true,
            allowed: true,
            mode: "licensed".to_string(),
            detail: "License is valid.".to_string(),
        },
        Ok(false) => Status {
            enforced: true,
            allowed: false,
            mode: "invalid".to_string(),
            detail: "License key was rejected.".to_string(),
        },
        Err(detail) => Status {
            enforced: true,
            allowed: false,
            mode: "error".to_string(),
            detail,
        },
    }
}

async fn validate(account: &str, key: &str) -> Result<bool, String> {
    let url = format!("https://api.keygen.sh/v1/accounts/{account}/licenses/actions/validate-key");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .map_err(|err| err.to_string())?;
    let mut body = serde_json::json!({ "meta": { "key": key } });
    if let Ok(product) = std::env::var("KEYGEN_PRODUCT_ID") {
        if !product.is_empty() {
            body["meta"]["scope"] = serde_json::json!({ "product": product });
        }
    }
    let response = client
        .post(url)
        .header("Content-Type", "application/vnd.api+json")
        .header("Accept", "application/vnd.api+json")
        .json(&body)
        .send()
        .await
        .map_err(|err| err.to_string())?;
    let payload: serde_json::Value = response.json().await.map_err(|err| err.to_string())?;
    Ok(payload
        .pointer("/meta/valid")
        .and_then(|value| value.as_bool())
        .unwrap_or(false))
}

fn env_flag(name: &str) -> bool {
    matches!(
        std::env::var(name).ok().as_deref(),
        Some("1" | "true" | "TRUE" | "yes" | "YES")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV: Mutex<()> = Mutex::new(());

    #[tokio::test]
    async fn debug_builds_bypass_by_default() {
        let _guard = ENV.lock().unwrap();
        std::env::remove_var("LESSCLOUD_LICENSE_ENFORCE");
        let status = check().await;
        assert!(status.allowed);
        assert_eq!(status.mode, "development");
    }

    #[tokio::test]
    async fn enforcement_without_a_key_is_refused() {
        let _guard = ENV.lock().unwrap();
        std::env::set_var("LESSCLOUD_LICENSE_ENFORCE", "1");
        std::env::remove_var("LESSCLOUD_LICENSE_KEY");
        std::env::remove_var("KEYGEN_ACCOUNT_ID");
        let status = check().await;
        std::env::remove_var("LESSCLOUD_LICENSE_ENFORCE");
        assert!(!status.allowed);
        assert_eq!(status.mode, "missing");
    }
}
