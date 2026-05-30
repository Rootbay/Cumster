use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use crate::views::{
    Shell, TaskManager, Webcam, FileManager, RemoteDesktop, Notes, Options,
    RegistryManager, ClipboardManager, AudioManager, OpenUrl, EnvManager,
    WindowWatcher, Recovery, Avnc, Keylogger, PremiumStyles
};
use dioxus::prelude::*;

#[component]
pub fn Popout(tab_type: String, hwid: String, username: String, hostname: String) -> Element {
    let auth = use_context::<AuthState>();
    let mut tab_state = use_context::<TabState>();

    let tab_type_cloned = tab_type.clone();
    let hwid_cloned = hwid.clone();
    let username_cloned = username.clone();
    let hostname_cloned = hostname.clone();

    use_future(move || {
        let t_type = tab_type_cloned.clone();
        let h_id = hwid_cloned.clone();
        let u_name = username_cloned.clone();
        let h_name = hostname_cloned.clone();
        async move {
            auth.restore_session().await;
            
            // Inject a mock tab into this window's tab_state so that webcam, shell, etc. can resolve the display name!
            let has_tab = tab_state.tabs.read().iter().any(|t| t.client_hwid.as_deref() == Some(h_id.as_str()));
            if !has_tab {
                tab_state.tabs.write().push(crate::tab_state::Tab {
                    id: format!("{}-{}", t_type, h_id),
                    title: format!("{}@{}", u_name, h_name),
                    tab_type: t_type.clone(),
                    client_hwid: Some(h_id.clone()),
                    client_username: Some(u_name.clone()),
                    client_hostname: Some(h_name.clone()),
                });
            }
        }
    });

    if !*auth.checked_persistence.read() {
        return rsx! {
            div { style: "display: flex; height: 100vh; width: 100vw; align-items: center; justify-content: center; background: #0a0b0e; color: var(--text-primary); font-family: 'Inter', sans-serif; font-size: 1rem; font-weight: 500; flex-direction: column; gap: 1rem;",
                // Premium Glowing Spinner (24px)
                div {
                    style: "position: relative; width: 24px; height: 24px; display: flex; align-items: center; justify-content: center;",
                    div {
                        style: "position: absolute; width: 100%; height: 100%; border: 2px solid rgba(255, 123, 36, 0.1); border-top-color: var(--accent); border-radius: 50%; animation: premium-spin 0.8s infinite linear; box-shadow: 0 0 8px rgba(255, 123, 36, 0.12);"
                    }
                }
                span {
                    style: "font-size: 11px; font-weight: 700; color: var(--text-primary); letter-spacing: 0.8px; animation: premium-fade 1.5s infinite ease-in-out; text-transform: uppercase; font-family: monospace;",
                    "Restoring Session..."
                }
                style {
                    "
                    @keyframes premium-spin {{
                        0% {{ transform: rotate(0deg); }}
                        100% {{ transform: rotate(360deg); }}
                    }}
                    @keyframes premium-fade {{
                        0%, 100% {{ opacity: 0.4; }}
                        50% {{ opacity: 0.95; }}
                    }}
                    "
                }
            }
        };
    }

    if !auth.is_authenticated() {
        return rsx! {
            div { style: "display: flex; height: 100vh; width: 100vw; align-items: center; justify-content: center; background: #000000; color: #ef4444; font-family: sans-serif; font-size: 1.2rem; font-weight: 500;",
                "Session authentication failed. Please login in the main app."
            }
        };
    }

    rsx! {
        PremiumStyles {}
        div {
            class: "h-screen w-screen flex flex-col overflow-hidden relative glass-panel",
            style: "background: #000; color: #fff;",
            
            match tab_type.as_str() {
                "shell" => rsx! { Shell { hwid: hwid.clone() } },
                "remotedesktop" => rsx! { RemoteDesktop { hwid: hwid.clone(), view_modal_title: None } },
                "filemanager" => rsx! { FileManager { hwid: hwid.clone() } },
                "webcam" => rsx! { Webcam { hwid: hwid.clone(), view_modal_title: None } },
                "audio" => rsx! { AudioManager { hwid: hwid.clone() } },
                "keylogger" => rsx! { Keylogger { hwid: hwid.clone() } },
                "registry" => rsx! { RegistryManager { hwid: hwid.clone() } },
                "avnc" => rsx! { Avnc { hwid: hwid.clone() } },
                "taskmanager" => rsx! { TaskManager { hwid: hwid.clone() } },
                "envmanager" => rsx! { EnvManager { hwid: hwid.clone() } },
                "clipboard" => rsx! { ClipboardManager { hwid: hwid.clone() } },
                "notes" => rsx! { Notes { hwid: hwid.clone() } },
                "options" => rsx! { Options { hwid: hwid.clone() } },
                "openurl" => rsx! { OpenUrl { hwid: hwid.clone() } },
                "windowwatcher" => rsx! { WindowWatcher { hwid: hwid.clone() } },
                "recovery" => rsx! { Recovery { hwid: hwid.clone() } },
                _ => rsx! { div { "Unknown tool: {tab_type}" } }
            }
        }
    }
}
