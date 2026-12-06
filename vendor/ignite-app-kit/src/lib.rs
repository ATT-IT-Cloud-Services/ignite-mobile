//! Shared shell for the native Ignite apps.
//!
//! One Dioxus codebase renders the native chrome (hoster switcher, settings,
//! push bridge) and embeds the hoster's website in a webview. Commerce rules
//! are enforced twice: here (the shell never enables checkout on a store-rule
//! platform) and on the server (`X-Ignite-Commerce` / `X-Ignite-Payments`).

pub mod brand;
pub mod capabilities;
pub mod hosters;
pub mod http;
pub mod launch;
pub mod platform;
pub mod push;
pub mod storage;
pub mod ui;

pub use brand::Brand;
pub use capabilities::Capabilities;
pub use hosters::{Hoster, HosterStore};
pub use launch::launch;
pub use platform::Platform;
