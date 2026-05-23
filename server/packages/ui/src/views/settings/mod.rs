use crate::auth_state::AuthState;
use dioxus::prelude::*;
use shared::models::auth::SettingsMap;
use lucide_dioxus::{CircleCheck, CircleX};
use crate::views::PremiumStyles;

mod appearance;
mod network;
mod security;

pub use appearance::AppearanceCard;
pub use network::NetworkCard;
pub use security::SecurityCard;

pub const SETTINGS_CSS: Asset = asset!("/assets/settings.css");

#[component]
pub fn Settings() -> Element {
    let auth = use_context::<AuthState>();

    // Settings state
    let mut theme = use_signal(|| "midnight".to_string());
    let mut animations = use_signal(|| true);
    let mut port = use_signal(|| "4433".to_string());
    let mut two_factor = use_signal(|| false);
    let mut notifications = use_signal(|| true);
    let mut loaded = use_signal(|| false);
    let mut saving = use_signal(|| false);
    let mut toast_msg = use_signal(|| None::<(String, bool)>); // (message, is_success)

    // Load settings from API on mount
    use_future(move || async move {
        let api_url = AuthState::api_url();
        if let Some(client) = auth.api_client() {
            if let Ok(resp) = client.get(format!("{}/api/settings", api_url)).send().await {
                if let Ok(map) = resp.json::<SettingsMap>().await {
                    if let Some(v) = map.get("theme") {
                        theme.set(v.clone());
                    }
                    if let Some(v) = map.get("animations") {
                        animations.set(v == "true");
                    }
                    if let Some(v) = map.get("quic_port") {
                        port.set(v.clone());
                    }
                    if let Some(v) = map.get("two_factor") {
                        two_factor.set(v == "true");
                    }
                    if let Some(v) = map.get("notifications") {
                        notifications.set(v == "true");
                    }
                    loaded.set(true);
                }
            }
        }
    });

    // Save a single setting
    let mut save_setting = move |key: String, value: String| {
        saving.set(true);
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                let mut map = SettingsMap::new();
                map.insert(key.clone(), value);
                match client
                    .put(format!("{}/api/settings", api_url))
                    .json(&map)
                    .send()
                    .await
                {
                    Ok(resp) if resp.status().is_success() => {
                        toast_msg.set(Some((format!("{} updated", key), true)));
                    }
                    _ => {
                        toast_msg.set(Some(("Failed to save".into(), false)));
                    }
                }
            }
            saving.set(false);

            // Auto-dismiss toast after 2s
            crate::sleep(std::time::Duration::from_secs(2)).await;
            toast_msg.set(None);
        });
    };

    // Apply theme to body
    use_effect(move || {
        let t = theme();
        spawn(async move {
            let js = format!(r#"document.body.setAttribute("data-theme", "{}");"#, t);
            let _ = dioxus::prelude::document::eval(&js);
        });
    });

    let auth_restart = auth;
    let restart_listener = move || {
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth_restart.api_client() {
                let _ = client
                    .post(format!("{}/api/settings/restart-listener", api_url))
                    .send()
                    .await;
            }
        });
    };

    let set_toast_error = move |msg: String| {
        toast_msg.set(Some((msg, false)));
        spawn(async move {
            crate::sleep(std::time::Duration::from_secs(2)).await;
            toast_msg.set(None);
        });
    };

    rsx! {
        PremiumStyles {}
        document::Link { rel: "stylesheet", href: SETTINGS_CSS }
        div { class: "view-container",
            div { class: "glass-panel",
                h2 { "Settings" }
                p { style: "color: var(--text-muted);",
                    "Configure your panel appearance, network bindings, and operator accounts."
                }
                if !loaded() {
                    div { style: "text-align:center;padding:2rem;color:var(--text-muted);",
                        "Loading settings..."
                    }
                }

                if loaded() {
                    div { class: "settings-grid",
                        AppearanceCard {
                            theme,
                            animations,
                            on_save: move |(k, v)| save_setting(k, v),
                        }
                        NetworkCard {
                            port,
                            saving: saving(),
                            on_save: move |(k, v)| save_setting(k, v),
                            on_restart: move |_| restart_listener(),
                            on_error: set_toast_error,
                        }
                        SecurityCard {
                            two_factor,
                            notifications,
                            on_save: move |(k, v)| save_setting(k, v),
                        }
                    }
                }
            }
        }

        // Toast notification
        if let Some((msg, is_ok)) = toast_msg() {
            div { class: if is_ok { "settings-toast settings-toast-success" } else { "settings-toast settings-toast-error" },
                if is_ok {
                    CircleCheck { size: 18 }
                } else {
                    CircleX { size: 18 }
                }
                span { "{msg}" }
            }
        }
    }
}
