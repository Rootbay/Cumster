use dioxus::prelude::*;
use lucide_dioxus::Globe;

// Browser SVG Icons mapping Lucide theme
#[allow(non_snake_case)]
pub fn ChromeIcon() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "16",
            height: "16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "12", cy: "12", r: "10" }
            circle { cx: "12", cy: "12", r: "4" }
            line { x1: "21.17", y1: "8", x2: "12", y2: "8" }
            line { x1: "3.95", y1: "6.06", x2: "8.54", y2: "14" }
            line { x1: "10.88", y1: "21.94", x2: "15.46", y2: "14" }
        }
    }
}

#[allow(non_snake_case)]
pub fn EdgeIcon() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "16",
            height: "16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M2 12C2 6.47715 6.47715 2 12 2C17.5228 2 22 6.47715 22 12C22 17.5228 17.5228 22 12 22" }
            path { d: "M12 2C6 2 4 8 4 12C4 16 7 20 12 20C17 20 20 15 20 12C20 9 16 6 12 6C8 6 6.5 9 6.5 12C6.5 15 9 16 12 16C15 16 16.5 14.5 16.5 13" }
        }
    }
}

#[allow(non_snake_case)]
pub fn FirefoxIcon() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "16",
            height: "16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 3.5 2.5 6 .5-1.5 1-2.5 1.5-2.5A6 6 0 0 1 21 15.5a7 7 0 0 1-14 0c0-1.5.5-3 1.5-1" }
            circle { cx: "12", cy: "15", r: "3" }
        }
    }
}

#[allow(non_snake_case)]
pub fn BrowserIcon(browser: String) -> Element {
    match browser.to_lowercase().as_str() {
        "chrome" | "google chrome" | "chromium" | "brave" | "vivaldi" | "opera" | "opera gx" => rsx! { ChromeIcon {} },
        "edge" | "microsoft edge" => rsx! { EdgeIcon {} },
        "firefox" | "mozilla firefox" | "librewolf" | "waterfox" | "tor browser" => rsx! { FirefoxIcon {} },
        _ => rsx! { Globe { size: 16 } }
    }
}
