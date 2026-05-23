use dioxus::prelude::*;
use crate::auth_state::AuthState;

#[component]
pub fn OsIcon(os_version: String) -> Element {
    let api_url = AuthState::api_url();
    let os_lower = os_version.to_lowercase();
    
    let icon_name = if os_lower.contains("windows") {
        if os_lower.contains("11") {
            "win11.png"
        } else {
            "win10.png"
        }
    } else if os_lower.contains("linux") {
        "linux.png"
    } else if os_lower.contains("mac") || os_lower.contains("darwin") || os_lower.contains("osx") || os_lower.contains("os x") {
        "mac.png"
    } else {
        ""
    };

    if icon_name.is_empty() {
        rsx! {
            span { style: "font-size: 10px; font-weight: bold; color: #94a3b8;", "?" }
        }
    } else {
        rsx! {
            img {
                src: "{api_url}/assets/os/{icon_name}",
                style: "width: 24px; height: 24px; object-fit: contain;",
                alt: "{os_version}"
            }
        }
    }
}
