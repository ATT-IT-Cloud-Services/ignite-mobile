//! Hoster directory: add a hosting company by URL, switch between them, keep
//! the list in a small JSON file.
//!
//! Discovery is protocol based: `GET <hoster>/.well-known/ignite-hoster` on the
//! API daemon. The customer web origin and the admin UI are not API daemons, so
//! the resolver also derives the usual `api.` / `admin.api.` hostnames.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::brand::{AppKind, Brand};
use crate::http;
use crate::storage;

const STORE_FILE: &str = "hosters.json";
const STORE_VERSION: u32 = 1;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ThemeTokens {
    pub bg_base: String,
    pub bg_card: String,
    pub bg_elevated: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_muted: String,
    pub border: String,
    pub primary: String,
    pub on_primary: String,
}

impl Default for ThemeTokens {
    fn default() -> Self {
        Self {
            bg_base: "#09090b".into(),
            bg_card: "#18181b".into(),
            bg_elevated: "#1f1f23".into(),
            text_primary: "#fafafa".into(),
            text_secondary: "#d4d4d8".into(),
            text_muted: "#a1a1aa".into(),
            border: "rgba(63,63,70,0.6)".into(),
            primary: "#2f6bf0".into(),
            on_primary: "#ffffff".into(),
        }
    }
}

/// Display metadata for the account signed in on the embedded platform.
///
/// The shell never receives credentials or session tokens: the website owns
/// the login and only sends the public profile fields after authentication.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub role: Option<String>,
    pub connected_at: u64,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hoster {
    pub id: String,
    pub brand_name: String,
    pub theme_slug: String,
    pub web_base_url: String,
    pub api_base_url: String,
    pub admin_base_url: Option<String>,
    pub admin_api_base_url: Option<String>,
    pub appearance_url: String,
    pub payment_methods: Vec<String>,
    pub commerce: bool,
    pub storefront: bool,
    pub tokens: ThemeTokens,
    pub added_at: u64,
    /// Persisted public account profile; the session itself lives in the webview.
    #[serde(default)]
    pub account: Option<Account>,
}

impl Hoster {
    /// Entry shown before the manifest answered (first launch / offline). The
    /// background refresh replaces it with the authoritative values.
    pub fn provisional(base_url: &str, kind: AppKind) -> Self {
        let id = id_for_url(base_url);
        let brand_name = if kind == AppKind::Discoverer {
            "elizon".to_string()
        } else {
            id.clone()
        };
        let api_base = derive_api_base(base_url);
        let normal_base = base_url.trim_end_matches('/').to_string();
        Self {
            id,
            brand_name,
            theme_slug: "elizon".into(),
            web_base_url: normal_base.clone(),
            appearance_url: format!("{}/public/appearance", api_base.trim_end_matches('/')),
            api_base_url: api_base,
            // The user enters the normal host; the admin target is derived and
            // confirmed by the manifest on first refresh.
            admin_base_url: if kind.is_admin() {
                Some(derive_admin_base(&normal_base))
            } else {
                None
            },
            admin_api_base_url: None,
            payment_methods: default_payment_methods(),
            commerce: !kind.is_admin(),
            storefront: !kind.is_admin(),
            tokens: ThemeTokens::default(),
            added_at: now_secs(),
            account: None,
        }
    }

    /// Base URL the webview opens. Admin apps embed the admin UI, not the shop.
    pub fn embed_base(&self, brand: Brand) -> &str {
        if brand.kind.is_admin() {
            self.admin_base_url.as_deref().unwrap_or(&self.web_base_url)
        } else {
            &self.web_base_url
        }
    }

    pub fn matches_url(&self, url: &str) -> bool {
        let target = url.trim_end_matches('/');
        self.web_base_url.trim_end_matches('/') == target
            || self
                .admin_base_url
                .as_deref()
                .map(|admin| admin.trim_end_matches('/') == target)
                .unwrap_or(false)
            || self.api_base_url.trim_end_matches('/') == target
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PaymentPolicy {
    /// Every method the hoster offers.
    #[default]
    All,
    /// Only the prepaid account balance.
    BalanceOnly,
    /// No method; checkout stays blocked even on a commerce platform.
    None,
}

impl PaymentPolicy {
    pub const fn as_str(self) -> &'static str {
        match self {
            PaymentPolicy::All => "all",
            PaymentPolicy::BalanceOnly => "balance-only",
            PaymentPolicy::None => "none",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            PaymentPolicy::All => "Alle Zahlungsarten",
            PaymentPolicy::BalanceOnly => "Nur Guthaben",
            PaymentPolicy::None => "Keine Zahlungen",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HosterStore {
    #[serde(default = "store_version")]
    pub version: u32,
    #[serde(default)]
    pub hosters: Vec<Hoster>,
    #[serde(default)]
    pub active: Option<String>,
    #[serde(default = "default_true")]
    pub push_enabled: bool,
    #[serde(default)]
    pub payment_policy: PaymentPolicy,
}

fn store_version() -> u32 {
    STORE_VERSION
}

fn default_true() -> bool {
    true
}

impl Default for HosterStore {
    fn default() -> Self {
        Self {
            version: STORE_VERSION,
            hosters: Vec::new(),
            active: None,
            push_enabled: true,
            payment_policy: PaymentPolicy::All,
        }
    }
}

impl HosterStore {
    pub fn load() -> Self {
        storage::read_text(STORE_FILE)
            .and_then(|raw| serde_json::from_str::<HosterStore>(&raw).ok())
            .unwrap_or_default()
    }

    /// Load, or seed with the app's default hoster on first launch.
    pub fn load_or_seed(brand: Brand) -> Self {
        let mut store = Self::load();

        // A brand app is hard-wired to its one hoster: the switcher and the
        // hoster list do not exist. Keep an existing account/session entry for
        // that hoster, but never expose a second provider.
        if brand.fixed_hoster {
            let default = Hoster::provisional(brand.default_base_url, brand.kind);
            let existing = store
                .hosters
                .iter()
                .find(|hoster| hoster.matches_url(&default.web_base_url) || hoster.id == default.id)
                .cloned();
            store.hosters = vec![existing.unwrap_or(default)];
            store.active = store.hosters.first().map(|hoster| hoster.id.clone());
            store.save();
            return store;
        }

        if store.hosters.is_empty() {
            let hoster = Hoster::provisional(brand.default_base_url, brand.kind);
            store.active = Some(hoster.id.clone());
            store.hosters.push(hoster);
        }
        if store.active.is_none()
            || !store
                .hosters
                .iter()
                .any(|hoster| Some(&hoster.id) == store.active.as_ref())
        {
            store.active = store.hosters.first().map(|hoster| hoster.id.clone());
        }
        store
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = storage::write_text(STORE_FILE, &json);
        }
    }

    pub fn active(&self) -> Option<&Hoster> {
        let active = self.active.as_ref()?;
        self.hosters.iter().find(|hoster| &hoster.id == active)
    }

    pub fn set_active(&mut self, id: &str) -> bool {
        if !self.hosters.iter().any(|hoster| hoster.id == id) {
            return false;
        }
        self.active = Some(id.to_string());
        self.save();
        true
    }

    pub fn upsert(&mut self, hoster: Hoster) {
        if let Some(existing) = self.hosters.iter_mut().find(|entry| {
            entry.id == hoster.id
                || entry.matches_url(&hoster.web_base_url)
                || hoster.matches_url(&entry.web_base_url)
        }) {
            let keep_active = self.active.as_deref() == Some(existing.id.as_str());
            let id = existing.id.clone();
            let account = existing.account.clone();
            *existing = hoster;
            existing.id = id.clone();
            if existing.account.is_none() {
                existing.account = account;
            }
            if keep_active {
                self.active = Some(id);
            }
        } else {
            let id = hoster.id.clone();
            if self.active.is_none() {
                self.active = Some(id);
            }
            self.hosters.push(hoster);
        }
        self.save();
    }

    /// Removes a hoster; the last one stays so the shell always has a target.
    pub fn remove(&mut self, id: &str) -> bool {
        if self.hosters.len() <= 1 {
            return false;
        }
        let before = self.hosters.len();
        self.hosters.retain(|hoster| hoster.id != id);
        if self.active.as_deref() == Some(id) {
            self.active = self.hosters.first().map(|hoster| hoster.id.clone());
        }
        let changed = self.hosters.len() != before;
        if changed {
            self.save();
        }
        changed
    }

    pub fn mark_push(&mut self, enabled: bool) {
        self.push_enabled = enabled;
        self.save();
    }

    pub fn mark_payment_policy(&mut self, policy: PaymentPolicy) {
        self.payment_policy = policy;
        self.save();
    }

    /// Stores the public profile the embedded website reported for the active
    /// hoster. Called when the user signs in or the page resolves a session.
    pub fn set_active_account(&mut self, account: Account) -> bool {
        let Some(active) = self.active.clone() else {
            return false;
        };
        let Some(hoster) = self.hosters.iter_mut().find(|hoster| hoster.id == active) else {
            return false;
        };
        if hoster.account.as_ref() == Some(&account) {
            return false;
        }
        hoster.account = Some(account);
        self.save();
        true
    }

    pub fn clear_active_account(&mut self) -> bool {
        let Some(active) = self.active.clone() else {
            return false;
        };
        let Some(hoster) = self.hosters.iter_mut().find(|hoster| hoster.id == active) else {
            return false;
        };
        if hoster.account.is_none() {
            return false;
        }
        hoster.account = None;
        self.save();
        true
    }
}

pub(crate) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn id_for_url(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(|host| host.replace("www.", "")))
        .unwrap_or_else(|| "hoster".to_string())
}

fn default_payment_methods() -> Vec<String> {
    [
        "mollie",
        "mollie_saved",
        "sepa",
        "guthaben",
        "invoice",
        "businessfund",
        "family_wallet",
    ]
    .iter()
    .map(|method| method.to_string())
    .collect()
}

/// `www.example.com` → `admin.example.com`; `admin.example.com` stays as is.
pub fn derive_admin_base(base: &str) -> String {
    let Ok(parsed) = url::Url::parse(base) else {
        return format!(
            "admin.{}",
            base.trim_start_matches("https://")
                .trim_start_matches("http://")
        );
    };
    let Some(host) = parsed.host_str() else {
        return base.to_string();
    };
    let scheme = parsed.scheme();
    let port = parsed
        .port()
        .map(|port| format!(":{port}"))
        .unwrap_or_default();
    let bare = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("api."))
        .unwrap_or(host);
    if bare.starts_with("admin.") {
        return format!("{scheme}://{bare}{port}");
    }
    format!("{scheme}://admin.{bare}{port}")
}

/// `www.example.com` → `api.example.com`, `admin.example.com` → `admin.api.example.com`.
pub fn derive_api_base(base: &str) -> String {
    let Ok(parsed) = url::Url::parse(base) else {
        return base.to_string();
    };
    let Some(host) = parsed.host_str() else {
        return base.to_string();
    };
    let scheme = parsed.scheme();
    let port = parsed
        .port()
        .map(|port| format!(":{port}"))
        .unwrap_or_default();
    if host.starts_with("api.") || host.starts_with("admin.api.") {
        return format!("{scheme}://{host}{port}");
    }
    if let Some(rest) = host.strip_prefix("admin.") {
        return format!("{scheme}://admin.api.{rest}{port}");
    }
    let bare = host.strip_prefix("www.").unwrap_or(host);
    format!("{scheme}://api.{bare}{port}")
}

/// Candidate manifest URLs tried in order. The direct well-known path wins when
/// the entered host really is an API daemon; the derived names cover the web and
/// admin UI origins users actually type.
fn manifest_candidates(base: &str) -> Vec<String> {
    let mut candidates = Vec::new();
    let trimmed = base.trim_end_matches('/');
    candidates.push(format!("{trimmed}/.well-known/ignite-hoster"));
    let derived = derive_api_base(trimmed);
    if derived.trim_end_matches('/') != trimmed {
        candidates.push(format!("{derived}/.well-known/ignite-hoster"));
    }
    // Some deployments expose the API under the web origin's `/api` prefix.
    candidates.push(format!("{trimmed}/api/.well-known/ignite-hoster"));
    candidates
}

#[derive(Debug, Deserialize)]
struct ManifestEnvelope {
    #[serde(default)]
    success: bool,
    hoster: Option<HosterManifest>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HosterManifest {
    schema_version: u32,
    id: String,
    brand_name: String,
    theme_slug: String,
    web_base_url: String,
    api_base_url: String,
    admin_base_url: Option<String>,
    admin_api_base_url: Option<String>,
    appearance_url: Option<String>,
    #[serde(default)]
    capabilities: ManifestCapabilities,
    #[serde(default)]
    clients: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct ManifestCapabilities {
    #[serde(default = "default_true")]
    storefront: bool,
    #[serde(default = "default_true")]
    commerce: bool,
    #[serde(default)]
    payments: ManifestPayments,
}

#[derive(Debug, Default, Deserialize)]
struct ManifestPayments {
    #[serde(default)]
    methods: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct AppearanceEnvelope {
    appearance: Appearance,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Appearance {
    #[serde(default)]
    brand_name: String,
    #[serde(default)]
    tokens: serde_json::Value,
}

fn host_base(host: &str) -> String {
    if host.parse::<std::net::IpAddr>().is_ok() {
        return host.to_string();
    }
    let labels: Vec<&str> = host.split('.').filter(|label| !label.is_empty()).collect();
    if labels.len() <= 2 {
        return labels.join(".");
    }
    labels[labels.len() - 2..].join(".")
}

fn url_host(value: &str) -> Option<String> {
    url::Url::parse(value)
        .ok()
        .and_then(|parsed| parsed.host_str().map(|host| host.to_lowercase()))
}

/// A manifest may describe `www.`/`api.`/`admin.` hosts of the same domain, but
/// never redirect the shell to an unrelated site. This is what keeps the app
/// from becoming a generic browser with a manifest.
fn validate_manifest_hosts(
    entered: &str,
    web: &str,
    api: &str,
    admin: Option<&str>,
    admin_api: Option<&str>,
) -> Result<(), String> {
    let entered_base = url_host(entered)
        .map(|host| host_base(&host))
        .ok_or_else(|| "Die eingegebene Adresse ist ungültig.".to_string())?;
    for (label, value) in [
        ("Website", Some(web)),
        ("API", Some(api)),
        ("Admin", admin),
        ("Admin-API", admin_api),
    ] {
        let Some(value) = value else { continue };
        let host =
            url_host(value).ok_or_else(|| format!("{label}-Adresse im Manifest ist ungültig."))?;
        if host_base(&host) != entered_base {
            return Err(format!(
                "Das Manifest verweist für {label} auf eine andere Domain ({host})."
            ));
        }
    }
    Ok(())
}

/// Resolve a URL entered by the user into a hoster record. Network errors are
/// returned as German sentences ready for the form error slot.
pub async fn resolve_hoster(input: &str, brand: Brand) -> Result<Hoster, String> {
    let base = http::normalize_base_url(input)?;
    let mut last_error = String::from("Unter dieser Adresse wurde kein Ignite-Hoster gefunden.");
    for candidate in manifest_candidates(&base) {
        match http::get_json::<ManifestEnvelope>(&candidate).await {
            Ok(envelope) => {
                let Some(manifest) = envelope.hoster else {
                    last_error =
                        "Die Adresse antwortet, liefert aber kein Hoster-Verzeichnis.".into();
                    continue;
                };
                if !envelope.success {
                    last_error = "Der Hoster meldet einen Fehler.".into();
                    continue;
                }
                return build_hoster(manifest, &base, brand).await;
            }
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

async fn build_hoster(
    manifest: HosterManifest,
    entered_base: &str,
    brand: Brand,
) -> Result<Hoster, String> {
    if manifest.schema_version != 1 {
        return Err(format!(
            "Dieser Hoster spricht Version {} des Verzeichnisses; die App unterstützt Version 1.",
            manifest.schema_version
        ));
    }
    let mut admin_base_url = manifest
        .admin_base_url
        .filter(|value| !value.trim().is_empty());
    if admin_base_url.is_none() && brand.kind.is_admin() {
        admin_base_url = Some(derive_admin_base(&manifest.web_base_url));
    }
    validate_manifest_hosts(
        entered_base,
        &manifest.web_base_url,
        &manifest.api_base_url,
        admin_base_url.as_deref(),
        manifest.admin_api_base_url.as_deref(),
    )?;
    if brand.kind.is_admin() && admin_base_url.is_none() {
        return Err("Dieser Hoster bietet keine Admin-Oberfläche an.".into());
    }
    if !manifest.clients.is_empty()
        && !manifest
            .clients
            .iter()
            .any(|client| client == brand.kind.as_str())
    {
        return Err(format!(
            "Dieser Hoster unterstützt die App „{}“ nicht.",
            brand.app_name
        ));
    }
    let api_base_url = manifest.api_base_url.trim_end_matches('/').to_string();
    let appearance_url = manifest
        .appearance_url
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| format!("{api_base_url}/public/appearance"));
    let tokens = fetch_tokens(&appearance_url).await.unwrap_or_default();
    let methods = if manifest.capabilities.payments.methods.is_empty() {
        default_payment_methods()
    } else {
        manifest.capabilities.payments.methods
    };
    Ok(Hoster {
        id: if manifest.id.trim().is_empty() {
            id_for_url(entered_base)
        } else {
            manifest.id
        },
        brand_name: if manifest.brand_name.trim().is_empty() {
            id_for_url(entered_base)
        } else {
            manifest.brand_name
        },
        theme_slug: manifest.theme_slug,
        web_base_url: manifest.web_base_url.trim_end_matches('/').to_string(),
        api_base_url,
        admin_base_url,
        admin_api_base_url: manifest.admin_api_base_url,
        appearance_url,
        payment_methods: methods,
        commerce: manifest.capabilities.commerce,
        storefront: manifest.capabilities.storefront,
        tokens,
        added_at: now_secs(),
        account: None,
    })
}

async fn fetch_tokens(appearance_url: &str) -> Result<ThemeTokens, String> {
    let envelope: AppearanceEnvelope = http::get_json(appearance_url).await?;
    let dark = envelope
        .appearance
        .tokens
        .get("dark")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let mut tokens = ThemeTokens::default();
    if !envelope.appearance.brand_name.trim().is_empty() {
        // The manifest brand wins; nothing to do here, but keeping the field
        // deserialized documents the contract.
    }
    let read = |name: &str| {
        dark.get(name)
            .and_then(|value| value.as_str())
            .map(|value| value.to_string())
    };
    if let Some(value) = read("--bg-base") {
        tokens.bg_base = value;
    }
    if let Some(value) = read("--bg-card") {
        tokens.bg_card = value;
    }
    if let Some(value) = read("--bg-elevated") {
        tokens.bg_elevated = value;
    }
    if let Some(value) = read("--text-primary") {
        tokens.text_primary = value;
    }
    if let Some(value) = read("--text-secondary") {
        tokens.text_secondary = value;
    }
    if let Some(value) = read("--text-muted") {
        tokens.text_muted = value;
    }
    if let Some(value) = read("--border") {
        tokens.border = value;
    }
    if let Some(value) = read("--primary") {
        tokens.primary = value;
    }
    if let Some(value) = read("--on-primary") {
        tokens.on_primary = value;
    }
    Ok(tokens)
}

/// Refresh a provisional/default hoster in the background.
pub async fn refresh_hoster(hoster: &Hoster, brand: Brand) -> Result<Hoster, String> {
    // Always refresh through the normal host. That is the address the user
    // entered; the manifest answers with the admin origin.
    resolve_hoster(&hoster.web_base_url, brand).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_api_hosts() {
        assert_eq!(
            derive_api_base("https://www.elizon.app"),
            "https://api.elizon.app"
        );
        assert_eq!(
            derive_api_base("https://admin.elizon.app"),
            "https://admin.api.elizon.app"
        );
        assert_eq!(
            derive_api_base("https://api.elizon.app"),
            "https://api.elizon.app"
        );
    }

    #[test]
    fn derives_the_admin_origin_from_the_normal_host() {
        assert_eq!(
            derive_admin_base("https://elizon.app"),
            "https://admin.elizon.app"
        );
        assert_eq!(
            derive_admin_base("https://www.elizon.app"),
            "https://admin.elizon.app"
        );
        assert_eq!(
            derive_admin_base("https://admin.elizon.app"),
            "https://admin.elizon.app"
        );
    }

    #[test]
    fn rejects_a_manifest_on_another_domain() {
        assert!(validate_manifest_hosts(
            "https://elizon.app",
            "https://www.elizon.app",
            "https://api.elizon.app",
            Some("https://admin.elizon.app"),
            Some("https://admin.api.elizon.app"),
        )
        .is_ok());
        assert!(validate_manifest_hosts(
            "https://elizon.app",
            "https://evil.example",
            "https://api.elizon.app",
            None,
            None,
        )
        .is_err());
    }

    #[test]
    fn admin_provisional_uses_the_normal_host_and_derives_admin() {
        let hoster = Hoster::provisional("https://elizon.app", AppKind::AdminMobile);
        assert_eq!(hoster.web_base_url, "https://elizon.app");
        assert_eq!(
            hoster.admin_base_url.as_deref(),
            Some("https://admin.elizon.app")
        );
    }

    #[test]
    fn store_never_drops_the_last_hoster() {
        let mut store = HosterStore::default();
        store.hosters.push(Hoster::provisional(
            "https://www.elizon.app",
            AppKind::Mobile,
        ));
        store.active = Some(store.hosters[0].id.clone());
        assert!(!store.remove(&store.hosters[0].id.clone()));
    }

    #[test]
    fn parses_the_published_manifest_shape() {
        let raw = r#"{
          "success": true,
          "hoster": {
            "schemaVersion": 1,
            "id": "www.elizon.app",
            "brandName": "elizon",
            "themeSlug": "elizon",
            "webBaseUrl": "https://www.elizon.app",
            "apiBaseUrl": "https://api.elizon.app",
            "adminBaseUrl": "https://admin.elizon.app",
            "adminApiBaseUrl": "https://admin.api.elizon.app",
            "appearanceUrl": "https://api.elizon.app/public/appearance",
            "capabilities": { "storefront": true, "commerce": true, "payments": { "enabled": true, "methods": ["mollie", "sepa"] } },
            "clients": ["mobile", "admin-mobile", "discoverer"]
          }
        }"#;
        let envelope: ManifestEnvelope = serde_json::from_str(raw).expect("manifest");
        let manifest = envelope.hoster.expect("hoster");
        assert_eq!(manifest.schema_version, 1);
        assert_eq!(manifest.brand_name, "elizon");
        assert_eq!(
            manifest.capabilities.payments.methods,
            vec!["mollie", "sepa"]
        );
        assert!(manifest.clients.iter().any(|client| client == "mobile"));
    }
}
