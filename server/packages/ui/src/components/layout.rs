use crate::auth_state::AuthState;
use crate::routes::Route;
use crate::tab_state::{Tab, TabState};
use crate::components::topbar::TopBar;
use crate::components::sidebar::Sidebar;
use crate::components::tabbar::TabBar;

use crate::views::{
    Dashboard, Clients, Builder, Settings, Shell, TaskManager, Webcam,
    FileManager, RemoteDesktop, Notes, Options, RegistryManager, ClipboardManager,
    AudioManager, OpenUrl, Chat, EnvManager, WindowWatcher, Recovery, Avnc, Keylogger,
    PremiumStyles
};
use dioxus::prelude::*;

#[component]
pub fn DashboardLayout() -> Element {
    let auth = use_context::<AuthState>();
    let nav = use_navigator();

    use_future(move || async move {
        auth.restore_session().await;
    });

    if !*auth.checked_persistence.read() {
        return rsx! {
            div { style: "display: flex; height: 100vh; width: 100vw; align-items: center; justify-content: center; background: #000000; color: var(--accent); font-family: sans-serif; font-size: 1.2rem; font-weight: 500; flex-direction: column; gap: 1rem;",
                div { style: "width: 40px; height: 40px; border: 4px solid rgba(255, 123, 36, 0.2); border-top-color: var(--accent); border-radius: 50%; animation: spin 1s linear infinite;" }
                "Restoring session..."
                style {
                    "@keyframes spin {{ to {{ transform: rotate(360deg); }} }}"
                }
            }
        };
    }

    if !auth.is_authenticated() {
        nav.push(Route::Login {});
        return rsx! {
            div { "Redirecting to login..." }
        };
    }

    let tab_state = use_context::<TabState>();
    
    use_future(move || {
        let tab_state_clone = tab_state.clone();
        async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                let to_reopen = crate::tab_state::take_tabs_to_reopen();
                for tab in to_reopen {
                    tab_state_clone.open_tab(tab);
                }
            }
        }
    });

    let tabs = tab_state.tabs.read();
    let active_id = tab_state.active_tab.read().clone();
    
    let active_tab = tabs.iter().find(|t| t.id == active_id).cloned().unwrap_or_else(|| {
        match active_id.as_str() {
            "clients" => Tab {
                id: "clients".to_string(),
                title: "Clients".to_string(),
                tab_type: "clients".to_string(),
                client_hwid: None,
                client_username: None,
                client_hostname: None,
            },
            "builder" => Tab {
                id: "builder".to_string(),
                title: "Builder".to_string(),
                tab_type: "builder".to_string(),
                client_hwid: None,
                client_username: None,
                client_hostname: None,
            },
            "settings" => Tab {
                id: "settings".to_string(),
                title: "Settings".to_string(),
                tab_type: "settings".to_string(),
                client_hwid: None,
                client_username: None,
                client_hostname: None,
            },
            _ => Tab {
                id: "dashboard".to_string(),
                title: "Dashboard".to_string(),
                tab_type: "dashboard".to_string(),
                client_hwid: None,
                client_username: None,
                client_hostname: None,
            }
        }
    });

    rsx! {
        PremiumStyles {}
        script {
            r#"
            document.addEventListener('mousemove', (e) => {{
                const backdrop = document.querySelector('.dashboard-backdrop');
                if (backdrop) {{
                    backdrop.style.setProperty('--mouse-x', e.clientX + 'px');
                    backdrop.style.setProperty('--mouse-y', e.clientY + 'px');
                }}
            }});
            "#
        }
        
        div {
            class: "h-screen w-screen flex flex-col overflow-hidden dashboard-backdrop",
            style: "background: #000;",
 
            div {
                class: "relative flex flex-col h-full",
                style: "z-index: 10;",
                
                TopBar {}
 
                div {
                    class: "flex flex-1 overflow-hidden",
                    
                    Sidebar {}
 
                    div {
                        class: "flex-1 flex flex-col overflow-hidden",
                        
                        if !tabs.is_empty() {
                            TabBar {}
                        }

                        div {
                            class: "flex-1 flex flex-col overflow-hidden relative glass-panel",
                            
                        match active_tab.tab_type.as_str() {
                            "dashboard" => rsx! { Dashboard {} },
                            "clients" => rsx! { Clients {} },
                            "builder" => rsx! { Builder {} },
                            "settings" => rsx! { Settings {} },
                            
                            // Client tool tabs
                            "shell" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { Shell { hwid } }
                            },
                            "remotedesktop" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { RemoteDesktop { hwid, view_modal_title: None } }
                            },
                            "filemanager" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { FileManager { hwid } }
                            },
                            "webcam" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { Webcam { hwid, view_modal_title: None } }
                            },
                            "audio" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { AudioManager { hwid } }
                            },
                            "keylogger" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { Keylogger { hwid } }
                            },
                            "registry" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { RegistryManager { hwid } }
                            },
                            "avnc" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { Avnc { hwid } }
                            },
                            "taskmanager" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { TaskManager { hwid } }
                            },
                            "envmanager" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { EnvManager { hwid } }
                            },
                            "clipboard" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { ClipboardManager { hwid } }
                            },
                            "notes" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { Notes { hwid } }
                            },
                            "options" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { Options { hwid } }
                            },
                            "openurl" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { OpenUrl { hwid } }
                            },
                            "windowwatcher" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { WindowWatcher { hwid } }
                            },
                            "recovery" => {
                                let hwid = active_tab.client_hwid.clone().unwrap_or_default();
                                rsx! { Recovery { hwid } }
                            },
                            
                            _ => rsx! { Dashboard {} }
                        }
                    }
                }
            }
        }
        }
    }
}
