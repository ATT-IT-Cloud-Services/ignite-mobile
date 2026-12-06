//! Host platform. Kept tiny on purpose: the capability rules depend on it.

use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform {
    Windows,
    Linux,
    Macos,
    Ios,
    Android,
}

impl Platform {
    pub const fn current() -> Self {
        if cfg!(target_os = "windows") {
            Platform::Windows
        } else if cfg!(target_os = "macos") {
            Platform::Macos
        } else if cfg!(target_os = "ios") {
            Platform::Ios
        } else if cfg!(target_os = "android") {
            Platform::Android
        } else {
            Platform::Linux
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Platform::Windows => "windows",
            Platform::Linux => "linux",
            Platform::Macos => "macos",
            Platform::Ios => "ios",
            Platform::Android => "android",
        }
    }

    /// Apple and Google store rules: no purchase path outside the store.
    pub const fn is_store_rule_platform(self) -> bool {
        matches!(self, Platform::Ios | Platform::Macos | Platform::Android)
    }

    pub const fn is_desktop(self) -> bool {
        matches!(self, Platform::Windows | Platform::Linux | Platform::Macos)
    }

    pub const fn can_open_external_browser(self) -> bool {
        self.is_desktop()
    }
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
