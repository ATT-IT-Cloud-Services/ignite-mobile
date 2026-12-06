//! What makes one app different from the other. Everything else is shared.

use std::sync::OnceLock;

/// Which family of surface the shell serves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppKind {
    /// Multi-hoster customer app (`ignite-mobile`).
    Mobile,
    /// Multi-hoster operator app (`ignite-admin-mobile`), embeds the admin UI.
    AdminMobile,
    /// Brand app (currently `elizon-discoverer`), fixed to one hoster by default.
    Discoverer,
}

impl AppKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            AppKind::Mobile => "mobile",
            AppKind::AdminMobile => "admin-mobile",
            AppKind::Discoverer => "discoverer",
        }
    }

    pub const fn is_admin(self) -> bool {
        matches!(self, AppKind::AdminMobile)
    }
}

/// Static definition of one app. Fields are `&'static str` so the value can be
/// stored in a `OnceLock` and copied into signals without allocation dance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brand {
    pub kind: AppKind,
    pub app_name: &'static str,
    pub short_name: &'static str,
    pub bundle_id: &'static str,
    pub tagline: &'static str,
    /// Base URL used to discover the first hoster and as the default target.
    pub default_base_url: &'static str,
    /// Path the embedded site opens on (the marketing home never exists here).
    pub entry_path: &'static str,
    /// Brand app: the hoster list is not user editable.
    pub fixed_hoster: bool,
    /// Accent used before the hoster appearance arrives.
    pub fallback_primary: &'static str,
}

impl Brand {
    pub const fn ignite_mobile() -> Self {
        Self {
            kind: AppKind::Mobile,
            app_name: "Ignite",
            short_name: "Ignite",
            bundle_id: "com.ignitepanel.mobile",
            tagline: "Ihre Hosting-Unternehmen, eine App",
            default_base_url: "https://www.elizon.app",
            entry_path: "/dashboard",
            fixed_hoster: false,
            fallback_primary: "#2f6bf0",
        }
    }

    pub const fn ignite_admin_mobile() -> Self {
        Self {
            kind: AppKind::AdminMobile,
            app_name: "Ignite Admin",
            short_name: "Ignite Admin",
            bundle_id: "com.ignitepanel.admin",
            tagline: "Mandanten und Marken zentral verwalten",
            default_base_url: "https://elizon.app",
            entry_path: "/",
            fixed_hoster: false,
            fallback_primary: "#2f6bf0",
        }
    }

    pub const fn elizon_discoverer() -> Self {
        Self {
            kind: AppKind::Discoverer,
            app_name: "elizon",
            short_name: "elizon",
            bundle_id: "com.ignitepanel.discoverer",
            tagline: "elizon entdecken",
            default_base_url: "https://www.elizon.app",
            entry_path: "/dashboard",
            fixed_hoster: true,
            fallback_primary: "#2f6bf0",
        }
    }

    /// Admin surfaces must not fall back to the customer web origin.
    pub const fn requires_admin_origin(&self) -> bool {
        self.kind.is_admin()
    }
}

static CURRENT: OnceLock<Brand> = OnceLock::new();

pub fn install(brand: Brand) {
    let _ = CURRENT.set(brand);
}

/// Active app definition. Every component reads from here instead of taking a
/// prop, so a screen cannot accidentally render with another app's rules.
pub fn current() -> Brand {
    *CURRENT.get_or_init(Brand::ignite_mobile)
}
