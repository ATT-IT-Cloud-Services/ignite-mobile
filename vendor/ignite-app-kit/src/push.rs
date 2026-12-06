//! Push token bridge.
//!
//! The native shell never talks to the API with a session; the embedded website
//! does. The shell therefore only owns the platform token and posts it into the
//! webview, where `NativePushBridge` registers it through the normal
//! authenticated endpoint. Desktop builds use the in-app relay channel
//! (`ELECTRON`); Android/iOS forward the FCM/APNs token (`MOBILE_NATIVE`),
//! provided by the native host through `IGNITE_PUSH_TOKEN` or a `push.token`
//! file in the data directory.

use crate::platform::Platform;
use crate::storage;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushRegistration {
    pub token: String,
    pub channel: &'static str,
    pub platform: &'static str,
}

/// A stable per-install token. Not a secret and not a session; the API ties it
/// to the authenticated user on registration.
pub fn device_token() -> String {
    if let Some(existing) = storage::read_text("device.token") {
        let trimmed = existing.trim();
        if trimmed.len() >= 8 && trimmed.len() <= 128 {
            return trimmed.to_string();
        }
    }
    let token = format!("ignite-desktop-{}", uuid::Uuid::new_v4());
    let _ = storage::write_text("device.token", &format!("{token}\n"));
    token
}

/// Token supplied by the native host (Firebase/APNs service).
pub fn native_token() -> Option<String> {
    if let Ok(raw) = std::env::var("IGNITE_PUSH_TOKEN") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    storage::read_text("push.token")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub fn registration() -> Option<PushRegistration> {
    let platform = Platform::current();
    if platform.is_desktop() {
        return Some(PushRegistration {
            token: device_token(),
            channel: "ELECTRON",
            platform: platform.as_str(),
        });
    }
    native_token().map(|token| PushRegistration {
        token,
        channel: "MOBILE_NATIVE",
        platform: platform.as_str(),
    })
}

/// JavaScript that hands the token to the embedded page. The page validates the
/// shape, ignores non-parent senders and registers it with the session cookie.
pub fn inject_script(registration: &PushRegistration) -> String {
    let payload = serde_json::json!({
        "type": "ignite.push.token",
        "token": registration.token,
        "channel": registration.channel,
        "platform": registration.platform,
    });
    format!(
        "(function(){{function p(){{var w=document.getElementById('ignite-embed');if(w&&w.contentWindow){{w.contentWindow.postMessage({payload},'*');}}}}p();setTimeout(p,1500);setTimeout(p,4000);}})();",
        payload = payload
    )
}

/// Removes the token when the user switches push off.
pub fn remove_script(registration: &PushRegistration) -> String {
    let payload = serde_json::json!({
        "type": "ignite.push.remove",
        "token": registration.token,
    });
    format!(
        "(function(){{var w=document.getElementById('ignite-embed');if(w&&w.contentWindow){{w.contentWindow.postMessage({payload},'*');}}}})();",
        payload = payload
    )
}
