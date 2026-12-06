//! Mirror of `packages/shared/src/client-capabilities.ts`.
//!
//! The shell encodes this into the `igniteCaps` query parameter on the first
//! embed navigation. The web proxy validates it, stores it in a cookie and
//! forwards it to the API as `X-Ignite-*` headers. Nothing here is a
//! credential; it only narrows what the surface may offer.

use serde::{Deserialize, Serialize};

use crate::brand::{AppKind, Brand};
use crate::hosters::Hoster;
use crate::platform::Platform;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Payments {
    pub enabled: bool,
    pub methods: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub v: u8,
    pub kind: String,
    pub platform: String,
    pub brand: Option<String>,
    pub theme_slug: Option<String>,
    pub hoster: Option<String>,
    pub home: bool,
    pub storefront: bool,
    pub commerce: bool,
    pub checkout: bool,
    pub push: bool,
    pub payments: Payments,
}

impl Capabilities {
    pub fn for_hoster(brand: Brand, hoster: &Hoster, platform: Platform) -> Self {
        // Store-rule platforms and admin surfaces never get a purchase path.
        // The server enforces the same rule from the forwarded headers.
        let commerce =
            !brand.kind.is_admin() && !platform.is_store_rule_platform() && hoster.commerce;

        let methods = if commerce {
            hoster.payment_methods.clone()
        } else {
            Vec::new()
        };

        Self {
            v: 1,
            kind: brand.kind.as_str().to_string(),
            platform: platform.as_str().to_string(),
            brand: Some(hoster.brand_name.clone()),
            theme_slug: Some(hoster.theme_slug.clone()),
            hoster: Some(hoster.id.clone()),
            home: brand.kind.is_admin(),
            storefront: commerce,
            commerce,
            checkout: commerce,
            push: true,
            payments: Payments {
                enabled: commerce && !methods.is_empty(),
                methods,
            },
        }
    }

    /// Applies the user's payment policy on top of the hoster offer. Store-rule
    /// platforms already have `commerce=false`, so this can only narrow.
    pub fn apply_payment_policy(&mut self, policy: crate::hosters::PaymentPolicy) {
        if !self.commerce {
            return;
        }
        match policy {
            crate::hosters::PaymentPolicy::All => {}
            crate::hosters::PaymentPolicy::BalanceOnly => {
                self.payments.methods.retain(|method| method == "guthaben");
                self.payments.enabled = !self.payments.methods.is_empty();
            }
            crate::hosters::PaymentPolicy::None => {
                self.payments.methods.clear();
                self.payments.enabled = false;
            }
        }
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// UTF-8 JSON → base64url without padding, matching the TypeScript decoder.
    pub fn encode(&self) -> String {
        let json = serde_json::to_vec(self).unwrap_or_else(|_| b"{}".to_vec());
        base64_url(&json)
    }

    /// First navigation URL for the embedded site. The web proxy redirects to
    /// the clean URL after persisting the context cookie.
    pub fn embed_url(&self, base_url: &str, entry_path: &str) -> String {
        let mut parsed = match url::Url::parse(base_url) {
            Ok(url) => url,
            Err(_) => return base_url.to_string(),
        };
        parsed.set_path(entry_path);
        parsed.set_query(None);
        parsed.set_fragment(None);
        {
            let mut query = parsed.query_pairs_mut();
            query.append_pair("igniteClient", &self.kind);
            query.append_pair("ignitePlatform", &self.platform);
            query.append_pair("igniteCaps", &self.encode());
        }
        parsed.to_string()
    }

    /// Human readable one-liner for the settings screen.
    pub fn summary(&self) -> String {
        if self.commerce {
            format!(
                "{} · Zahlung: {}",
                self.platform,
                if self.payments.methods.is_empty() {
                    "keine".to_string()
                } else {
                    self.payments.methods.join(", ")
                }
            )
        } else {
            format!("{} · Shop deaktiviert", self.platform)
        }
    }
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64_url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() * 4).div_ceil(3));
    for chunk in bytes.chunks(3) {
        let a = chunk[0] as u32;
        let b = chunk.get(1).copied().unwrap_or(0) as u32;
        let c = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (a << 16) | (b << 8) | c;
        out.push(ALPHABET[((triple >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((triple >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[((triple >> 6) & 63) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[(triple & 63) as usize] as char);
        }
    }
    out
}

/// Convenience for tests and the admin app: does this app ever get commerce?
pub fn commerce_allowed(brand: Brand, platform: Platform) -> bool {
    !brand.kind.is_admin() && !platform.is_store_rule_platform()
}

pub fn kind_label(kind: AppKind) -> &'static str {
    match kind {
        AppKind::Mobile => "Ignite Mobile",
        AppKind::AdminMobile => "Ignite Admin",
        AppKind::Discoverer => "Marken-App",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_ts_encoding() {
        // Same alphabet and padding rules as packages/shared.
        assert_eq!(base64_url(b"{\"v\":1}"), "eyJ2IjoxfQ");
        assert_eq!(base64_url(b"a"), "YQ");
        assert_eq!(base64_url(b"ab"), "YWI");
    }

    #[test]
    fn encoded_payload_matches_the_web_decoder_vector() {
        // Vector generated by packages/shared/src/client-capabilities.test.ts.
        let capabilities = Capabilities {
            v: 1,
            kind: "mobile".into(),
            platform: "windows".into(),
            brand: Some("elizon".into()),
            theme_slug: Some("elizon".into()),
            hoster: Some("www.elizon.app".into()),
            home: false,
            storefront: true,
            commerce: true,
            checkout: true,
            push: true,
            payments: Payments {
                enabled: true,
                methods: vec!["mollie".into(), "sepa".into()],
            },
        };
        assert_eq!(
            capabilities.encode(),
            "eyJ2IjoxLCJraW5kIjoibW9iaWxlIiwicGxhdGZvcm0iOiJ3aW5kb3dzIiwiYnJhbmQiOiJlbGl6b24iLCJ0aGVtZVNsdWciOiJlbGl6b24iLCJob3N0ZXIiOiJ3d3cuZWxpem9uLmFwcCIsImhvbWUiOmZhbHNlLCJzdG9yZWZyb250Ijp0cnVlLCJjb21tZXJjZSI6dHJ1ZSwiY2hlY2tvdXQiOnRydWUsInB1c2giOnRydWUsInBheW1lbnRzIjp7ImVuYWJsZWQiOnRydWUsIm1ldGhvZHMiOlsibW9sbGllIiwic2VwYSJdfX0"
        );
    }

    #[test]
    fn payment_policy_only_narrows_the_hoster_offer() {
        let mut capabilities = Capabilities {
            v: 1,
            kind: "mobile".into(),
            platform: "windows".into(),
            brand: Some("elizon".into()),
            theme_slug: Some("elizon".into()),
            hoster: Some("www.elizon.app".into()),
            home: false,
            storefront: true,
            commerce: true,
            checkout: true,
            push: true,
            payments: Payments {
                enabled: true,
                methods: vec!["mollie".into(), "sepa".into(), "guthaben".into()],
            },
        };
        capabilities.apply_payment_policy(crate::hosters::PaymentPolicy::BalanceOnly);
        assert_eq!(capabilities.payments.methods, vec!["guthaben".to_string()]);
        capabilities.apply_payment_policy(crate::hosters::PaymentPolicy::None);
        assert!(capabilities.payments.methods.is_empty());
        assert!(!capabilities.payments.enabled);
    }
}
