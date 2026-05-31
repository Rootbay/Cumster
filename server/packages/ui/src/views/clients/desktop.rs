#![cfg(feature = "desktop")]

use crate::auth_state::AuthState;
use crate::views::{
    FileManager, Notes, Options, RegistryManager, RemoteDesktop, Shell, TaskManager, Webcam, ClipboardManager, AudioManager, OpenUrl,
    Chat, EnvManager, WindowWatcher, Recovery, Avnc,
};
use dioxus::prelude::*;
use shared::models::client::ClientInfo;

use super::sysinfo::SysInfoContent;

use crate::views::PremiumStyles;

#[derive(Clone, Props, PartialEq)]
pub struct SubWindowProps {
    pub hwid: String,
    pub token: Option<String>,
    pub view_type: String,
    pub sysinfo: Option<ClientInfo>,
    pub username: Option<String>,
    pub hostname: Option<String>,
}

#[component]
pub fn SubWindowApp(props: SubWindowProps) -> Element {
    let mut auth = AuthState::new();
    let token = props.token.clone();
    use_hook(move || {
        auth.token.set(token.clone());
    });
    use_context_provider(|| auth);

    // Provide TabState for popped out windows to prevent panics and resolve display names
    let mut tab_state = crate::tab_state::TabState::new();
    let hwid = props.hwid.clone();
    let username = props.username.clone().unwrap_or_else(|| "Unknown".to_string());
    let hostname = props.hostname.clone().unwrap_or_else(|| "Unknown".to_string());
    let view_type = props.view_type.clone();
    
    let u_name_hook = username.clone();
    let h_name_hook = hostname.clone();
    let vt_hook = view_type.clone();
    let hwid_hook = hwid.clone();
    use_hook(move || {
        tab_state.tabs.write().push(crate::tab_state::Tab {
            id: format!("{}-{}", vt_hook, hwid_hook),
            title: format!("{}@{}", u_name_hook, h_name_hook),
            tab_type: vt_hook.clone(),
            client_hwid: Some(hwid_hook.clone()),
            client_username: Some(u_name_hook.clone()),
            client_hostname: Some(h_name_hook.clone()),
        });
    });
    use_context_provider(|| tab_state);

    // Create a Drop tracker that requests reopening the tab in the main window when this popout is closed
    let tracker_tab = crate::tab_state::Tab {
        id: format!("{}-{}", props.view_type, props.hwid),
        title: format!("{}@{}", username, hostname),
        tab_type: props.view_type.clone(),
        client_hwid: Some(props.hwid.clone()),
        client_username: Some(username.clone()),
        client_hostname: Some(hostname.clone()),
    };
    use_hook(move || {
        #[derive(Clone)]
        struct DropTracker {
            tab: crate::tab_state::Tab,
            created_at: std::time::Instant,
        }
        impl Drop for DropTracker {
            fn drop(&mut self) {
                // Only request re-open if the window has been active for more than 1.5 seconds.
                // This filters out any premature Dioxus component unmounts during the initial frame load.
                if self.created_at.elapsed() > std::time::Duration::from_millis(1500) {
                    let tab = self.tab.clone();
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        tokio::spawn(async move {
                            // Delay reopening by 500ms to allow winit event loop to complete window destruction safely
                            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                            crate::tab_state::request_reopen_tab(tab);
                        });
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        crate::tab_state::request_reopen_tab(tab);
                    }
                }
            }
        }
        DropTracker {
            tab: tracker_tab,
            created_at: std::time::Instant::now(),
        }
    });

    use_effect(move || {
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client.get(format!("{}/api/settings", api_url)).send().await {
                    if let Ok(map) = resp
                        .json::<std::collections::HashMap<String, String>>()
                        .await
                    {
                        let theme = map
                            .get("theme")
                            .cloned()
                            .unwrap_or_else(|| "midnight".to_string());
                        let js =
                            format!(r#"document.body.setAttribute("data-theme", "{}");"#, theme);
                        let _ = dioxus::prelude::document::eval(&js);
                    }
                }
            }
        });
    });

    let padding = match props.view_type.as_str() {
        "remotedesktop" | "webcam" | "clipboard" | "shell" | "openurl" | "chat" | "avnc" | "keylogger" | "filemanager" | "registry" => "0",
        _ => "1.5rem",
    };

    let style_content = format!(
        r#"
        body {{
            margin: 0;
            padding: 0;
            background-color: #101114;
            background-image: linear-gradient(180deg, #151515 0%, #0f1012 100%);
            color: #f4f1ea;
            font-family: 'Inter', -apple-system, sans-serif;
        }}
        .sub-window-root {{
            width: 100vw;
            height: 100vh;
            overflow: hidden;
            margin: 0;
            padding: 0;
            box-sizing: border-box;
            display: flex;
            flex-direction: column;
            background-color: #101114;
            background-image: linear-gradient(180deg, #151515 0%, #0f1012 100%);
            color: #f4f1ea;
        }}
        "#,
    );

    rsx! {
        PremiumStyles {}
        document::Style { "{style_content}" }
        div { class: "sub-window-root",


            div {
                style: format!("flex: 1; display: flex; flex-direction: column; overflow: hidden; padding: {};", padding),
                match props.view_type.as_str() {
                    "options" => rsx! {
                        Options { hwid: props.hwid.clone() }
                    },
                    "notes" => rsx! {
                        Notes { hwid: props.hwid.clone() }
                    },
                    "shell" => rsx! {
                        Shell { hwid: props.hwid.clone() }
                    },
                    "filemanager" => rsx! {
                        FileManager { hwid: props.hwid.clone() }
                    },
                    "registry" => rsx! {
                        RegistryManager { hwid: props.hwid.clone() }
                    },
                    "remotedesktop" => rsx! {
                        RemoteDesktop { hwid: props.hwid.clone(), view_modal_title: None }
                    },
                    "avnc" => rsx! {
                        Avnc { hwid: props.hwid.clone() }
                    },
                    "taskmanager" => rsx! {
                        TaskManager { hwid: props.hwid.clone() }
                    },
                    "envmanager" => rsx! {
                        EnvManager { hwid: props.hwid.clone() }
                    },
                    "webcam" => rsx! {
                        Webcam { hwid: props.hwid.clone(), view_modal_title: None }
                    },
                    "clipboard" => rsx! {
                        ClipboardManager { hwid: props.hwid.clone() }
                    },
                    "audio" => rsx! {
                        AudioManager { hwid: props.hwid.clone() }
                    },
                    "openurl" => rsx! {
                        OpenUrl { hwid: props.hwid.clone() }
                    },
                    "chat" => rsx! {
                        Chat { hwid: props.hwid.clone() }
                    },
                    "windowwatcher" => rsx! {
                        WindowWatcher { hwid: props.hwid.clone() }
                    },
                    "recovery" => rsx! {
                        Recovery { hwid: props.hwid.clone() }
                    },
                    "keylogger" => rsx! {
                        crate::views::Keylogger { hwid: props.hwid.clone() }
                    },
                    "sysinfo" => {
                        if let Some(info) = props.sysinfo.clone() {
                            rsx! {
                                SysInfoContent { info }
                            }
                        } else {
                            rsx! { "No sysinfo provided" }
                        }
                    }
                    _ => rsx! { "Unknown view" },
                }
            }
        }
    }
}

pub fn spawn_sub_window(
    hwid: String,
    token: Option<String>,
    view_type: &str,
    title: &str,
    width: f64,
    height: f64,
    sysinfo: Option<ClientInfo>,
    username: Option<String>,
    hostname: Option<String>,
) {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
    dioxus::desktop::window().new_window(
        VirtualDom::new_with_props(
            SubWindowApp,
            SubWindowProps {
                hwid,
                token,
                view_type: view_type.to_string(),
                sysinfo,
                username,
                hostname,
            },
        ),
        Config::new()
            .with_disable_drag_drop_handler(true)
            .with_window(
                WindowBuilder::new()
                    .with_title(title)
                    .with_inner_size(LogicalSize::new(width, height))
                    .with_always_on_top(false),
            )
            .with_custom_head(
                r#"<script src="https://cdn.tailwindcss.com"></script>"#.to_string()
            ),
    );
}
