use dioxus::prelude::*;
use ignite_app_kit::brand::Brand;
use ignite_app_kit::ui::AppShell;

fn main() {
    ignite_app_kit::launch(Brand::ignite_mobile(), app);
}

fn app() -> Element {
    rsx! {
        AppShell {}
    }
}
