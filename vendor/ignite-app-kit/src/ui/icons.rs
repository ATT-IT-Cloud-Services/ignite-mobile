use dioxus::prelude::*;

fn shell(path: &'static str) -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.8",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            width: "20",
            height: "20",
            "aria-hidden": "true",
            path { d: path }
        }
    }
}

pub fn hosts_icon() -> Element {
    shell("M4 7.5 12 3l8 4.5-8 4.5-8-4.5Zm0 9L12 12l8 4.5-8 4.5-8-4.5Zm0-4.5L12 16.5 20 12")
}

pub fn settings_icon() -> Element {
    shell("M12 15.5a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7Zm7.4-2.1.1-1.4-.1-1.4 2-1.5-2-3.5-2.4 1a7.7 7.7 0 0 0-2.4-1.4L14.2 2h-4.4L9.4 4.6A7.7 7.7 0 0 0 7 6L4.6 5l-2 3.5 2 1.5a8.6 8.6 0 0 0 0 2.8l-2 1.5 2 3.5L7 18a7.7 7.7 0 0 0 2.4 1.4L9.8 22h4.4l.4-2.6A7.7 7.7 0 0 0 17 18l2.4 1 2-3.5-2-1.5Z")
}

pub fn reload_icon() -> Element {
    shell("M20 12a8 8 0 1 1-2.3-5.6M20 4v5h-5")
}

pub fn external_icon() -> Element {
    shell("M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5")
}

pub fn close_icon() -> Element {
    shell("M6 6l12 12M18 6 6 18")
}

pub fn plus_icon() -> Element {
    shell("M12 5v14M5 12h14")
}
