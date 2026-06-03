use crate::tab_state::TabState;
use crate::auth_state::AuthState;
use dioxus::prelude::*;
use lucide_dioxus::{X, ExternalLink};

#[cfg(feature = "desktop")]
use crate::views::clients::desktop::spawn_sub_window;

fn tab_prefix(tab_type: &str) -> &'static str {
    match tab_type {
        "remotedesktop" => "RDP",
        "shell" => "SH",
        "filemanager" => "FE",
        "webcam" => "CAM",
        "audio" => "AUD",
        "keylogger" => "KEY",
        "registry" => "REG",
        "avnc" => "AVNC",
        "taskmanager" => "TASK",
        "envmanager" => "ENV",
        "clipboard" => "CLIP",
        "notes" => "NOTE",
        "openurl" => "URL",
        "windowwatcher" => "WIN",
        "recovery" => "REC",
        _ => "",
    }
}

#[component]
pub fn TabBar() -> Element {
    let tab_state = use_context::<TabState>();
    let auth = use_context::<AuthState>();
    let tabs = tab_state.tabs.read().clone();
    let active = tab_state.active_tab.read().clone();

    rsx! {
        div {
            id: "main-tabbar-zone",
            class: "flex items-center h-9 overflow-x-auto select-none",
            style: "background: var(--surface-solid); border-bottom: 1px solid var(--border-subtle); transition: all 0.2s ease;",


            
            for tab in tabs.iter() {
                {
                    let is_active = active == tab.id;
                    let tab_id = tab.id.clone();
                    let prefix = tab_prefix(&tab.tab_type);
                    
                    rsx! {
                        button {
                            key: "{tab.id}",
                            draggable: "true",
                            "data-tab-info": {
                                serde_json::json!({
                                    "id": tab.id.clone(),
                                    "title": tab.title.clone(),
                                    "tab_type": tab.tab_type.clone(),
                                    "client_hwid": tab.client_hwid.clone(),
                                    "client_username": tab.client_username.clone(),
                                    "client_hostname": tab.client_hostname.clone(),
                                }).to_string()
                            },
                            ondragend: {
                                let tab = tab.clone();
                                let auth_token = auth.token.read().clone();
                                let tab_state_clone = tab_state.clone();
                                move |e| {
                                    let x = e.client_coordinates().x;
                                    let y = e.client_coordinates().y;
                                    let tab_id_pop = tab.id.clone();
                                    let tab_type = tab.tab_type.clone();
                                    let hwid = tab.client_hwid.clone().unwrap_or_default();
                                    let username = tab.client_username.clone();
                                    let hostname = tab.client_hostname.clone();
                                    let tab_title = tab.title.clone();
                                    let token = auth_token.clone();
                                    
                                    spawn(async move {
                                        let size_eval = document::eval("return [window.innerWidth, window.innerHeight];").await;
                                        let (w, h) = match size_eval {
                                            Ok(val) => {
                                                if let Some(arr) = val.as_array() {
                                                    let w = arr.get(0).and_then(|v| v.as_f64()).unwrap_or(1200.0);
                                                    let h = arr.get(1).and_then(|v| v.as_f64()).unwrap_or(750.0);
                                                    (w, h)
                                                } else {
                                                    (1200.0, 750.0)
                                                }
                                            }
                                            _ => (1200.0, 750.0)
                                        };
                                        
                                        if x < 0.0 || y < 0.0 || x > w || y > h {
                                            // Dragged outside! Popout!
                                            #[cfg(feature = "desktop")]
                                            {
                                                let title = format!("Cumster - Popout: {}", tab_title);
                                                let (pop_w, pop_h) = match tab_type.as_str() {
                                                    "notes" => (600.0, 650.0),
                                                    "sysinfo" => (760.0, 620.0),
                                                    "options" => (750.0, 650.0),
                                                    "audio" => (650.0, 480.0),
                                                    "openurl" => (500.0, 400.0),
                                                    _ => (1050.0, 650.0),
                                                };
                                                spawn_sub_window(
                                                    hwid.clone(),
                                                    token,
                                                    &tab_type,
                                                    &title,
                                                    pop_w,
                                                    pop_h,
                                                    None,
                                                    username.clone(),
                                                    hostname.clone(),
                                                );
                                            }
                                            tab_state_clone.close_tab(&tab_id_pop);
                                        }
                                    });
                                }
                            },
                            onclick: move |_| {
                                let mut active_ref = tab_state.active_tab;
                                active_ref.set(tab_id.clone());
                            },
                            class: "group client-tab-btn flex items-center gap-1.5 px-3 h-full min-w-[80px] max-w-[180px] relative transition-colors duration-150",
                            style: format!(
                                "background: {}; border-right: 1px solid var(--border-subtle); color: {}; outline: none;",
                                if is_active { "var(--surface-glass)" } else { "transparent" },
                                if is_active { "var(--text-primary)" } else { "var(--text-secondary)" }
                            ),
                            
                            if is_active {
                                div {
                                    class: "absolute top-0 left-0 right-0 h-[2px]",
                                    style: "background: var(--accent);"
                                }
                            }
                            
                            if !prefix.is_empty() {
                                span {
                                    class: "text-[9px] font-mono font-bold px-1 rounded",
                                    style: format!(
                                        "background: {}; color: {};",
                                        if is_active { "var(--accent-dim)" } else { "rgba(255,255,255,0.05)" },
                                        if is_active { "var(--accent)" } else { "var(--text-secondary)" }
                                    ),
                                    "{prefix}"
                                }
                            }
                            
                            span {
                                class: "text-xs truncate flex-1 text-left",
                                "{tab.title}"
                            }
                            
                            // Pop out button
                            {
                                let tab_id_pop = tab.id.clone();
                                let tab_type = tab.tab_type.clone();
                                let hwid = tab.client_hwid.clone().unwrap_or_default();
                                let username = tab.client_username.clone();
                                let hostname = tab.client_hostname.clone();
                                let tab_title = tab.title.clone();
                                rsx! {
                                    span {
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            
                                            #[cfg(feature = "desktop")]
                                            {
                                                let title = format!("Cumster - Popout: {}", tab_title);
                                                let token = auth.token.read().clone();
                                                let (pop_w, pop_h) = match tab_type.as_str() {
                                                    "notes" => (600.0, 650.0),
                                                    "sysinfo" => (760.0, 620.0),
                                                    "options" => (750.0, 650.0),
                                                    "audio" => (650.0, 480.0),
                                                    "openurl" => (500.0, 400.0),
                                                    _ => (1050.0, 650.0),
                                                };
                                                spawn_sub_window(
                                                    hwid.clone(),
                                                    token,
                                                    &tab_type,
                                                    &title,
                                                    pop_w,
                                                    pop_h,
                                                    None,
                                                    username.clone(),
                                                    hostname.clone(),
                                                );
                                            }
                                            
                                            #[cfg(not(feature = "desktop"))]
                                            {
                                                let u_name = username.clone().unwrap_or_default();
                                                let h_name = hostname.clone().unwrap_or_default();
                                                let popout_url = format!("/popout/{}/{}/{}/{}", tab_type, hwid, u_name, h_name);
                                                let js_code = format!(
                                                    "setTimeout(() => {{ window.open('{}', '_blank', 'width=1000,height=700,menubar=no,toolbar=no,location=no,status=no'); }}, 50);",
                                                    popout_url
                                                );
                                                spawn(async move {
                                                    let _ = document::eval(&js_code).await;
                                                });
                                            }
                                            
                                            tab_state.close_tab(&tab_id_pop);
                                        },
                                        class: "opacity-0 group-hover:opacity-100 flex items-center justify-center w-4 h-4 rounded hover:bg-white/10 transition-all mr-1 text-[var(--text-secondary)] hover:text-white",
                                        title: "Pop out tab into window",
                                        ExternalLink { size: 10 }
                                    }
                                }
                            }
                            
                            // Close button
                            {
                                let tab_id_close = tab.id.clone();
                                rsx! {
                                    span {
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            tab_state.close_tab(&tab_id_close);
                                        },
                                        class: "opacity-0 group-hover:opacity-100 flex items-center justify-center w-4 h-4 rounded hover:bg-white/10 transition-all text-[var(--text-secondary)] hover:text-white",
                                        title: "Close tab",
                                        X { size: 10 }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            script {
                "{TABBAR_DRAG_JS}"
            }
        }
    }
}

const TABBAR_DRAG_JS: &str = r#"
(function() {
    function setupDragAndDrop() {
        // Global dragover to set move cursor ANYWHERE in the main window during active drags
        document.addEventListener('dragover', (e) => {
            e.preventDefault();
            e.dataTransfer.dropEffect = 'move';
        }, true);

        document.addEventListener('dragenter', (e) => {
            e.preventDefault();
            e.dataTransfer.dropEffect = 'move';
        }, true);

        // Global native dragstart to synchronously set dataTransfer (Capture Phase)
        document.addEventListener('dragstart', (e) => {
            let target = e.target;
            while (target && target !== document) {
                if (target.classList && target.classList.contains('client-tab-btn')) {
                    break;
                }
                target = target.parentNode;
            }
            if (target && target.classList && target.classList.contains('client-tab-btn')) {
                const info = target.getAttribute('data-tab-info');
                if (info) {
                    e.dataTransfer.setData('application/cumster-tab', info);
                    e.dataTransfer.setData('text/plain', info);
                }
                e.dataTransfer.effectAllowed = 'move';
                target.style.opacity = '0.4';
            }
        }, true);

        // Global dragend to restore visual opacity (Capture Phase)
        document.addEventListener('dragend', (e) => {
            let target = e.target;
            while (target && target !== document) {
                if (target.classList && target.classList.contains('client-tab-btn')) {
                    break;
                }
                target = target.parentNode;
            }
            if (target && target.classList && target.classList.contains('client-tab-btn')) {
                target.style.opacity = '1.0';
            }
        }, true);
    }

    setupDragAndDrop();
})();
"#;
