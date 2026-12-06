//! Blocking HTTP for manifest/appearance lookups.
//!
//! Runs on a worker thread from the UI. Timeouts and a response size cap keep a
//! hostile or broken hoster from hanging the shell.

use std::time::Duration;

const MAX_BODY_BYTES: usize = 512 * 1024;

pub async fn get_json<T: serde::de::DeserializeOwned>(url: &str) -> Result<T, String> {
    validate_url(url)?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .connect_timeout(Duration::from_secs(6))
        .user_agent(concat!("IgniteShell/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|error| format!("Netzwerk: {error}"))?;
    let response = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|error| format!("Verbindung: {error}"))?;
    let status = response.status();
    let body = response
        .bytes()
        .await
        .map_err(|error| format!("Antwort: {error}"))?;
    if body.len() > MAX_BODY_BYTES {
        return Err("Antwort ist zu groß.".to_string());
    }
    if !status.is_success() {
        return Err(format!("Der Hoster antwortet mit HTTP {status}."));
    }
    serde_json::from_slice(&body).map_err(|error| format!("Ungültige Antwort: {error}"))
}

/// Only http(s). Localhost is allowed for development; everything else must be
/// https so a mistyped hoster URL cannot downgrade the session.
pub fn validate_url(raw: &str) -> Result<(), String> {
    if raw.trim().is_empty() {
        return Err("Bitte eine Adresse eingeben.".to_string());
    }
    let parsed = url::Url::parse(raw).map_err(|_| "Ungültige Adresse.".to_string())?;
    match parsed.scheme() {
        "https" => Ok(()),
        "http" if is_loopback(&parsed) => Ok(()),
        "http" => Err("Bitte eine HTTPS-Adresse verwenden.".to_string()),
        _ => Err("Nur HTTP(S)-Adressen werden unterstützt.".to_string()),
    }
}

fn is_loopback(url: &url::Url) -> bool {
    matches!(
        url.host_str(),
        Some("localhost") | Some("127.0.0.1") | Some("::1")
    )
}

/// Adds the scheme a user usually forgets and strips trailing slashes.
pub fn normalize_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Bitte eine Adresse eingeben.".to_string());
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let parsed = url::Url::parse(&with_scheme).map_err(|_| "Ungültige Adresse.".to_string())?;
    validate_url(parsed.as_str())?;
    let mut base = parsed;
    base.set_path("");
    base.set_query(None);
    base.set_fragment(None);
    Ok(base.as_str().trim_end_matches('/').to_string())
}
