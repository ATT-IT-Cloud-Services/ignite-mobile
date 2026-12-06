//! Platform launch. Android/iOS use the Dioxus mobile webview, everything else
//! opens a resizable desktop window.

use dioxus::prelude::*;

use crate::brand::{self, Brand};

pub fn launch(brand: Brand, app: fn() -> Element) {
    brand::install(brand);

    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        dioxus::LaunchBuilder::mobile().launch(app);
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};

        let window = WindowBuilder::new()
            .with_title(brand.app_name)
            .with_inner_size(LogicalSize::new(460.0, 900.0))
            .with_min_inner_size(LogicalSize::new(360.0, 560.0));

        // A stable, app-specific WebView profile keeps cookies, localStorage and
        // the session across restarts. The shell itself never stores a token.
        let webview_data = crate::storage::data_dir().join("webview");
        let _ = std::fs::create_dir_all(&webview_data);

        let config = Config::new()
            .with_window(window)
            .with_data_directory(webview_data)
            .with_background_color((9, 9, 11, 255))
            .with_disable_context_menu(false)
            // The shell page may never navigate away; external links are
            // handed to the system browser by the embed bridge.
            .with_navigation_handler(|url| {
                url.starts_with("http://dioxus.index.html")
                    || url.starts_with("https://dioxus.index.html")
                    || url == "about:blank"
            });

        dioxus::LaunchBuilder::desktop()
            .with_cfg(config)
            .launch(app);
    }
}
