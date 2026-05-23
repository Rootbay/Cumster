use dioxus::prelude::*;
use shared::models::env::{EnvRequest, EnvResponse};
use shared::models::task::TaskResult;
use crate::auth_state::AuthState;
use lucide_dioxus::{Terminal, Search, Plus, RefreshCw, Trash2, Pencil, X, Check, TriangleAlert, Key};

#[component]
pub fn EnvManager(hwid: String) -> Element {
    let auth = use_context::<AuthState>();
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
            style: "display: flex; flex-direction: column; width: 100%; height: 100%; padding: 1.5rem; gap: 1.25rem; box-sizing: border-box; background: var(--bg); color: var(--text); overflow: hidden; position: relative;",
            
            // Custom CSS animations injection
            style {
                r#"
                @keyframes spin {{
                    0% {{ transform: rotate(0deg); }}
                    100% {{ transform: rotate(360deg); }}
                }}
                .animate-spin {{
                    animation: spin 1.2s linear infinite;
                }}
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

            // Header Section
            div {
                style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid var(--border); padding-bottom: 0.75rem; flex-shrink: 0;",
                div {
                    style: "display: flex; align-items: center; gap: 10px;",
                    span {
                        style: "color: var(--accent); display: inline-flex; align-items: center; justify-content: center; background: var(--accent-glow); padding: 8px; border-radius: 10px; border: 1px solid var(--border);",
                        Terminal { size: 20 }
                    }
                    div {
                        h2 { style: "margin: 0; font-size: 1.15rem; font-weight: 600; color: var(--text); letter-spacing: -0.01em;",
                            "Environment Variables"
                        }
                        p { style: "margin: 0; font-size: 0.75rem; color: var(--text-muted);",
                            "Manage processes environment variables for the remote client"
                        }
                    }
                }
                div {
                    style: "display: flex; align-items: center; gap: 8px;",
                    button {
                        style: "background: rgba(255, 255, 255, 0.03); border: 1px solid var(--border); border-radius: 8px; color: var(--text); display: inline-flex; align-items: center; gap: 6px; padding: 0.5rem 0.8rem; font-size: 0.8rem; font-weight: 600; cursor: pointer; transition: all 0.2s;",
                        onclick: {
                            let mut request_env = request_env.clone();
                            move |_| {
                                request_env(EnvRequest::GetEnv);
                            }
                        },
                        span {
                            class: if is_loading() { "animate-spin" } else { "" },
                            style: "display: inline-flex; align-items: center;",
                            RefreshCw { size: 14 }
                        }
                        "Refresh"
                    }
                    button {
                        style: "background: var(--accent); border: 1px solid transparent; border-radius: 8px; color: #fff; display: inline-flex; align-items: center; gap: 6px; padding: 0.5rem 0.8rem; font-size: 0.8rem; font-weight: 600; cursor: pointer; transition: all 0.2s;",
                        onclick: move |_| {
                            modal_key.set(String::new());
                            modal_value.set(String::new());
                            modal_is_edit.set(false);
                            show_modal.set(true);
                        },
                        Plus { size: 14 }
                        "New Variable"
                    }
                }
            }

            // Search Bar & Stats
            div {
                style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem; flex-shrink: 0;",
                div {
                    style: "position: relative; flex: 1; max-width: 400px; display: flex; align-items: center;",
                    input {
                        class: "premium-input",
                        style: "width: 100%; padding: 0.45rem 0.75rem 0.45rem 2rem; font-size: 0.82rem; outline: none; border-radius: 8px;",
                        placeholder: "Filter environment variables...",
                        value: "{search_query}",
                        oninput: move |e| search_query.set(e.value().clone()),
                    }
                    span {
                        style: "position: absolute; left: 0.65rem; color: var(--text-muted); display: inline-flex; align-items: center; pointer-events: none;",
                        Search { size: 14 }
                    }
                    if !search_query().is_empty() {
                        button {
                            style: "position: absolute; right: 0.65rem; background: transparent; border: none; color: var(--text-muted); cursor: pointer; padding: 0; display: inline-flex; align-items: center;",
                            onclick: move |_| search_query.set(String::new()),
                            X { size: 14 }
                        }
                    }
                }
                div {
                    style: "font-size: 0.75rem; color: var(--text-muted); font-weight: 500;",
                    if filtered_vars.len() == env_vars().len() {
                        "Showing all {env_vars().len()} variables"
                    } else {
                        "Showing {filtered_vars.len()} of {env_vars().len()} variables"
                    }
                }
            }

            // Variables Grid Table
            div {
                style: "flex: 1; border: 1px solid var(--border); border-radius: 10px; background: rgba(28, 25, 23, 0.4); display: flex; flex-direction: column; overflow: hidden; min-height: 0;",
                
                // Table Header
                div {
                    style: "display: grid; grid-template-columns: 280px 1fr 100px; padding: 0.75rem 1rem; border-bottom: 1px solid var(--border); background: rgba(0, 0, 0, 0.15); font-size: 0.75rem; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; flex-shrink: 0;",
                    div { "Variable Name (Key)" }
                    div { "Value" }
                    div { style: "text-align: right;", "Actions" }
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
                        for (index, (k, v)) in filtered_vars.into_iter().enumerate() {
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
                                    style: "display: flex; justify-content: flex-end; gap: 8px;",
                                    
                                    // Edit button
                                    button {
                                        class: "action-btn",
                                        style: "background: transparent; border: none; padding: 4px; border-radius: 4px; color: #38bdf8; cursor: pointer; display: inline-flex; align-items: center; justify-content: center;",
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
                                        class: "action-btn",
                                        style: "background: transparent; border: none; padding: 4px; border-radius: 4px; color: #f87171; cursor: pointer; display: inline-flex; align-items: center; justify-content: center;",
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
            if let Some(msg) = status_msg() {
                div {
                    style: format!("display: flex; align-items: center; gap: 8px; padding: 0.5rem 1rem; border-radius: 8px; font-size: 0.75rem; font-weight: 500; flex-shrink: 0; {}",
                        if status_is_error() {
                            "background: rgba(239, 68, 68, 0.08); border: 1px solid rgba(239, 68, 68, 0.15); color: #f87171;"
                        } else {
                            "background: rgba(16, 185, 129, 0.08); border: 1px solid rgba(16, 185, 129, 0.15); color: #34d399;"
                        }
                    ),
                    if status_is_error() {
                        TriangleAlert { size: 14 }
                    } else {
                        Check { size: 14 }
                    }
                    span { "{msg}" }
                }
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
