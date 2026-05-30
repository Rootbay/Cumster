use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use shared::models::env::{EnvRequest, EnvResponse};
use shared::models::task::TaskResult;
use lucide_dioxus::{Terminal, Search, Plus, RefreshCw, Trash2, Pencil, X, Check, TriangleAlert, Key};

#[component]
pub fn EnvManager(hwid: String) -> Element {
    let css_keyframes = r#"
        @keyframes premium-progress-bar {
            0% { left: -40%; }
            100% { left: 100%; }
        }
        @keyframes premium-spin {
            0% { transform: rotate(0deg); }
            100% { transform: rotate(360deg); }
        }
        @keyframes premium-fade {
            0%, 100% { opacity: 0.4; }
            50% { opacity: 0.95; }
        }
    "#;

    let auth = use_context::<AuthState>();
    let tab_state = use_context::<TabState>();
    let display_name = tab_state.tabs.read()
        .iter()
        .find(|t| t.client_hwid.as_deref() == Some(hwid.as_str()))
        .map(|t| {
            let user = t.client_username.as_deref().unwrap_or("Unknown");
            let host = t.client_hostname.as_deref().unwrap_or("Unknown");
            format!("{}@{}", user, host)
        })
        .unwrap_or_else(|| hwid.chars().take(8).collect::<String>());

    let mut env_vars = use_signal(Vec::<(String, String)>::new);
    let mut search_query = use_signal(String::new);
    let mut last_result_id = use_signal(|| 0i64);
    let mut is_loading = use_signal(|| false);
    let mut status_msg = use_signal(|| Some("Connecting to environment manager...".to_string()));
    let mut status_is_error = use_signal(|| false);

    // Modal state for Add/Edit
    let mut show_modal = use_signal(|| false);
    let mut modal_key = use_signal(String::new);
    let mut modal_value = use_signal(String::new);
    let mut modal_is_edit = use_signal(|| false);

    // Request helper
    let request_env = {
        let hwid = hwid.clone();
        let auth = auth.clone();
        move |req: EnvRequest| {
            let hwid = hwid.clone();
            let auth = auth.clone();
            is_loading.set(true);
            spawn(async move {
                if let Some(client) = auth.api_client() {
                    let url = format!("{}/api/clients/{}/env", AuthState::api_url(), hwid);
                    match client.post(&url).json(&req).send().await {
                        Ok(resp) => {
                            if !resp.status().is_success() {
                                status_msg.set(Some(format!("HTTP error: {}", resp.status())));
                                status_is_error.set(true);
                                is_loading.set(false);
                            }
                        }
                        Err(e) => {
                            status_msg.set(Some(format!("Connection error: {}", e)));
                            status_is_error.set(true);
                            is_loading.set(false);
                        }
                    }
                } else {
                    status_msg.set(Some("Auth token missing".to_string()));
                    status_is_error.set(true);
                    is_loading.set(false);
                }
            });
        }
    };

    // Initial load when component is mounted
    let hwid_for_effect = hwid.clone();
    let mut request_env_for_effect = request_env.clone();
    use_effect(move || {
        if hwid_for_effect.is_empty() {
            return;
        }
        request_env_for_effect(EnvRequest::GetEnv);
    });

    // Polling loop for environment task results
    let poll_hwid = hwid.clone();
    let auth_poll = auth.clone();
    use_future(move || {
        let poll_hwid = poll_hwid.clone();
        let auth_poll = auth_poll.clone();
        async move {
            loop {
                crate::sleep(std::time::Duration::from_millis(1500)).await;

                if poll_hwid.is_empty() {
                    continue;
                }

                let url = format!(
                    "{}/api/clients/{}/results?plugin_id=12&since_id={}",
                    AuthState::api_url(),
                    poll_hwid,
                    last_result_id.peek()
                );

                if let Some(client) = auth_poll.api_client() {
                    if let Ok(resp) = client.get(&url).send().await {
                        if let Ok(results) = resp.json::<Vec<TaskResult>>().await {
                            for result in results {
                                if result.id > *last_result_id.peek() {
                                    last_result_id.set(result.id);
                                }

                                if let Some(data) = &result.data {
                                    if let Ok(env_resp) = serde_json::from_value::<EnvResponse>(data.clone()) {
                                        match env_resp {
                                            EnvResponse::EnvList(list) => {
                                                env_vars.set(list);
                                                is_loading.set(false);
                                                status_msg.set(Some("Environment variables loaded".to_string()));
                                                status_is_error.set(false);
                                            }
                                            EnvResponse::Success { message } => {
                                                status_msg.set(Some(message));
                                                status_is_error.set(false);
                                                // Trigger a refresh
                                                let url_get = format!("{}/api/clients/{}/env", AuthState::api_url(), poll_hwid);
                                                let _ = client.post(&url_get).json(&EnvRequest::GetEnv).send().await;
                                            }
                                            EnvResponse::Error(err) => {
                                                status_msg.set(Some(format!("Client error: {}", err)));
                                                status_is_error.set(true);
                                                is_loading.set(false);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    let filtered_vars = env_vars().into_iter().filter(|(k, v)| {
        let q = search_query().to_lowercase();
        k.to_lowercase().contains(&q) || v.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-transparent",
            document::Style { "{css_keyframes}" }
            
            // Custom CSS animations injection
            style {
                r#"
                @keyframes fadeIn {{
                    from {{ opacity: 0; }}
                    to {{ opacity: 1; }}
                }}
                .env-row:hover {{
                    background: rgba(255, 255, 255, 0.02) !important;
                }}
                .action-btn {{
                    opacity: 0.4;
                    transition: opacity 0.2s;
                }}
                .env-row:hover .action-btn {{
                    opacity: 1;
                }}
                "#
            }

            // Standard Toolbar
            div {
                class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
                
                // Left
                div {
                    class: "flex items-center gap-2",
                    Terminal { size: 13, style: "color: var(--accent);" }
                    span { class: "text-xs font-medium text-[var(--text-primary)]", "{display_name}" }
                }

                // Right
                div {
                    class: "flex items-center gap-1",
                    
                    // Search Bar
                    div {
                        class: "relative flex items-center mr-2",
                        input {
                            class: "bg-[#1a1a1a] text-[10px] font-mono text-[var(--text-primary)] pl-6 pr-6 py-1 rounded border border-[var(--border-subtle)] outline-none focus:border-[var(--accent)] transition-colors w-[200px]",
                            placeholder: "Filter variables...",
                            value: "{search_query}",
                            oninput: move |e| search_query.set(e.value().clone()),
                        }
                        span {
                            class: "absolute left-1.5 text-[var(--text-secondary)] pointer-events-none",
                            Search { size: 11 }
                        }
                        if !search_query().is_empty() {
                            button {
                                class: "absolute right-1.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)]",
                                onclick: move |_| search_query.set(String::new()),
                                X { size: 11 }
                            }
                        }
                    }

                    div { class: "w-px h-4 bg-[var(--border-subtle)] mx-1" }
                    
                    button {
                        class: "flex items-center justify-center w-7 h-7 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                        title: "Refresh",
                        onclick: {
                            let mut request_env = request_env.clone();
                            move |_| {
                                request_env(EnvRequest::GetEnv);
                            }
                        },
                        RefreshCw { size: 13 }
                    }
                    button {
                        class: "flex items-center justify-center w-7 h-7 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                        title: "New Variable",
                        onclick: move |_| {
                            modal_key.set(String::new());
                            modal_value.set(String::new());
                            modal_is_edit.set(false);
                            show_modal.set(true);
                        },
                        Plus { size: 13 }
                    }
                }
            }

            // Variables Grid Table
            div {
                class: "flex-1 flex flex-col overflow-hidden bg-[#0a0a0f] relative",
                
                if is_loading() && !env_vars().is_empty() {
                    // Beautiful sliding glowing indicator at the top of the table
                    div {
                        class: "absolute top-0 left-0 right-0 h-[3px] z-10 overflow-hidden",
                        style: "background: rgba(255, 123, 36, 0.05);",
                        div {
                            class: "h-full bg-gradient-to-r from-transparent via-[var(--accent)] to-transparent",
                            style: "width: 40%; position: absolute; animation: premium-progress-bar 1.4s infinite linear; box-shadow: 0 0 8px var(--accent);",
                        }
                    }
                }
                
                if is_loading() && env_vars().is_empty() {
                    // Premium Glassmorphic Glowing Loader overlay
                    div {
                        class: "absolute inset-0 flex flex-col items-center justify-center gap-3 text-[var(--text-secondary)] z-20",
                        style: "background: rgba(10, 11, 14, 0.6); backdrop-filter: blur(4px);",
                        
                        // Outer glowing spinner (24px)
                        div {
                            style: "position: relative; width: 24px; height: 24px; display: flex; align-items: center; justify-content: center;",
                            div {
                                style: "position: absolute; width: 100%; height: 100%; border: 2px solid rgba(255, 123, 36, 0.1); border-top-color: var(--accent); border-radius: 50%; animation: premium-spin 0.8s infinite linear; box-shadow: 0 0 8px rgba(255, 123, 36, 0.12);"
                            }
                        }
                        
                        // Descriptive typography
                        div {
                            class: "flex flex-col items-center gap-1",
                            span {
                                style: "font-size: 11px; font-weight: 700; color: var(--text-primary); letter-spacing: 0.8px; animation: premium-fade 1.5s infinite ease-in-out;",
                                "RETRIEVING ENVIRONMENT VARIABLES"
                            }
                            span {
                                style: "font-size: 9px; color: var(--text-muted); opacity: 0.7;",
                                "Waiting for client response..."
                            }
                        }
                    }
                }
                
                // Table Header
                div {
                    class: "flex px-4 py-2 border-b border-[var(--border-subtle)] bg-[var(--surface-hover)] text-[10px] font-semibold text-[var(--text-secondary)] uppercase tracking-wider shrink-0",
                    div { class: "w-[280px]", "Variable Name (Key)" }
                    div { class: "flex-1", "Value" }
                    div { class: "w-[100px] text-right", "Actions" }
                }

                // Table Body (Scrollable)
                div {
                    style: "flex: 1; overflow-y: auto; display: flex; flex-direction: column; min-height: 0;",
                    if filtered_vars.is_empty() {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 3rem 1rem; color: var(--text-muted); gap: 0.5rem;",
                            TriangleAlert { size: 24, style: "color: var(--text-muted); opacity: 0.6;" }
                            span { style: "font-size: 0.8rem; font-weight: 500;", "No environment variables found" }
                        }
                    } else {
                        for (index, (k, v)) in filtered_vars.clone().into_iter().enumerate() {
                            div {
                                key: "{k}",
                                class: "env-row",
                                style: format!("display: grid; grid-template-columns: 280px 1fr 100px; padding: 0.65rem 1rem; font-size: 0.82rem; border-bottom: 1px solid rgba(255, 255, 255, 0.03); align-items: center; background: {};",
                                    if index % 2 == 0 { "transparent" } else { "rgba(255, 255, 255, 0.01)" }
                                ),
                                
                                // Key
                                div {
                                    style: "font-family: monospace; font-weight: 600; color: #818cf8; word-break: break-all; padding-right: 1rem;",
                                    "{k}"
                                }
                                
                                // Value
                                div {
                                    style: "font-family: monospace; color: var(--text); word-break: break-all; white-space: pre-wrap; max-height: 80px; overflow-y: auto; padding-right: 1rem; scrollbar-width: thin;",
                                    "{v}"
                                }
                                
                                // Actions
                                div {
                                    class: "w-[100px] flex justify-end gap-2",
                                    
                                    // Edit button
                                    button {
                                        class: "action-btn bg-transparent border-none p-1 rounded text-[#38bdf8] hover:bg-white/10 cursor-pointer flex items-center justify-center",
                                        title: "Edit Variable",
                                        onclick: {
                                            let k = k.clone();
                                            let v = v.clone();
                                            move |_| {
                                                modal_key.set(k.clone());
                                                modal_value.set(v.clone());
                                                modal_is_edit.set(true);
                                                show_modal.set(true);
                                            }
                                        },
                                        Pencil { size: 14 }
                                    }

                                    // Delete button
                                    button {
                                        class: "action-btn bg-transparent border-none p-1 rounded text-[#f87171] hover:bg-white/10 cursor-pointer flex items-center justify-center",
                                        title: "Delete Variable",
                                        onclick: {
                                            let k = k.clone();
                                            let mut request_env = request_env.clone();
                                            move |_| {
                                                request_env(EnvRequest::RemoveEnv { key: k.clone() });
                                            }
                                        },
                                        Trash2 { size: 14 }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Status Bar at the bottom
            div {
                style: "display:flex;align-items:center;justify-content:space-between;padding:6px 16px;background:var(--surface-glass);backdrop-filter:blur(8px);border-top:1px solid var(--border-subtle);font-size:11px;color:var(--text-secondary);font-family:monospace;letter-spacing:0.3px;",
                span {
                    class: "flex items-center gap-1.5",
                    if is_loading() {
                        span {
                            class: "w-1.5 h-1.5 rounded-full bg-[var(--accent)]",
                            style: "box-shadow: 0 0 8px var(--accent); animation: premium-fade 1.2s infinite ease-in-out;"
                        }
                    }
                    if let Some(msg) = status_msg() {
                        span { "{msg.to_uppercase()}" }
                    } else {
                        span { "READY" }
                    }
                }
                span { "{filtered_vars.len()} / {env_vars().len()} ITEMS" }
            }

            // Custom Dialog Modal Overlay
            if show_modal() {
                div {
                    style: "position: absolute; top: 0; left: 0; right: 0; bottom: 0; background: rgba(10, 10, 15, 0.85); backdrop-filter: blur(8px); display: flex; align-items: center; justify-content: center; z-index: 50; animation: fadeIn 0.15s ease-out;",
                    div {
                        style: "width: 460px; background: #1a1a24; border: 1px solid var(--border); border-radius: 12px; padding: 1.5rem; display: flex; flex-direction: column; gap: 1.25rem; box-shadow: 0 20px 40px rgba(0,0,0,0.6);",
                        
                        // Header
                        div {
                            style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid var(--border); padding-bottom: 0.75rem;",
                            div {
                                style: "display: flex; align-items: center; gap: 8px;",
                                span {
                                    style: "color: var(--accent); display: inline-flex; align-items: center;",
                                    Key { size: 16 }
                                }
                                h3 { style: "margin: 0; font-size: 1rem; font-weight: 600; color: var(--text);",
                                    if modal_is_edit() { "Edit Environment Variable" } else { "New Environment Variable" }
                                }
                            }
                            button {
                                style: "background: transparent; border: none; color: var(--text-muted); cursor: pointer; padding: 4px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center;",
                                onclick: move |_| show_modal.set(false),
                                X { size: 16 }
                            }
                        }

                        // Key Input
                        div {
                            style: "display: flex; flex-direction: column; gap: 0.5rem;",
                            label { style: "font-size: 0.72rem; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em;", "Variable Name (Key)" }
                            input {
                                class: "premium-input premium-input-mono",
                                style: "font-size: 0.82rem; padding: 0.55rem 0.75rem; width: 100%; box-sizing: border-box; outline: none; border-radius: 8px;",
                                placeholder: "e.g. CUMSTER_PATH",
                                disabled: modal_is_edit(),
                                value: "{modal_key}",
                                oninput: move |e| modal_key.set(e.value().clone()),
                            }
                        }

                        // Value Input
                        div {
                            style: "display: flex; flex-direction: column; gap: 0.5rem;",
                            label { style: "font-size: 0.72rem; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em;", "Value" }
                            textarea {
                                class: "premium-input premium-input-mono",
                                style: "font-size: 0.82rem; padding: 0.55rem 0.75rem; width: 100%; box-sizing: border-box; outline: none; border-radius: 8px; height: 120px; resize: vertical;",
                                placeholder: "e.g. C:\\Users\\Administrator\\AppData",
                                value: "{modal_value}",
                                oninput: move |e| modal_value.set(e.value().clone()),
                            }
                        }

                        // Footer Buttons
                        div {
                            style: "display: flex; justify-content: flex-end; gap: 0.75rem; margin-top: 0.5rem;",
                            button {
                                style: "background: rgba(255, 255, 255, 0.03); border: 1px solid var(--border); color: var(--text); border-radius: 8px; padding: 0.5rem 1rem; font-size: 0.8rem; font-weight: 600; cursor: pointer; transition: all 0.2s;",
                                onclick: move |_| show_modal.set(false),
                                "Cancel"
                            }
                            button {
                                style: "background: var(--accent); border: 1px solid transparent; color: #fff; border-radius: 8px; padding: 0.5rem 1rem; font-size: 0.8rem; font-weight: 600; cursor: pointer; transition: all 0.2s;",
                                onclick: {
                                    let mut request_env = request_env.clone();
                                    move |_| {
                                        let k = modal_key().trim().to_string();
                                        let v = modal_value().to_string();
                                        if !k.is_empty() {
                                            request_env(EnvRequest::SetEnv { key: k, value: v });
                                            show_modal.set(false);
                                        }
                                    }
                                },
                                "Save"
                            }
                        }
                    }
                }
            }
        }
    }
}
