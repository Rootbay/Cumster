mod helpers;
mod modals;
mod table;
mod toolbar;
mod tree;

use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use shared::models::registry::{
    RegistryHive, RegistryRequest, RegistryResponse, RegistryValue, RegistryValueData,
};
use shared::models::task::TaskResult;
use std::collections::{HashSet, HashMap};

use helpers::get_full_display_path;
use modals::{NewKeyDialog, NewValueDialog, EditValueDialog};
use table::RegistryValueList;
use toolbar::RegistryToolbar;
use tree::RegistryTree;

fn do_dispatch(
    auth: AuthState,
    hwid: String,
    action: RegistryRequest,
    mut is_loading: Signal<bool>,
    mut status_msg: Signal<String>,
) {
    if hwid.is_empty() {
        return;
    }
    is_loading.set(true);
    status_msg.set("Waiting for client...".into());
    spawn(async move {
        let api_url = AuthState::api_url();
        if let Some(client) = auth.api_client() {
            let _ = client
                .post(format!("{}/api/clients/{}/registry", api_url, hwid))
                .json(&action)
                .send()
                .await;
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn do_navigate(
    hive: RegistryHive,
    path: String,
    auth: AuthState,
    hwid: String,
    mut subkeys: Signal<Vec<String>>,
    mut values: Signal<Vec<RegistryValue>>,
    mut path_input: Signal<String>,
    is_loading: Signal<bool>,
    status_msg: Signal<String>,
) {
    subkeys.set(vec![]);
    values.set(vec![]);
    path_input.set(get_full_display_path(&hive, &path));
    do_dispatch(
        auth,
        hwid,
        RegistryRequest::ListKeysAndValues { hive, path },
        is_loading,
        status_msg,
    );
}

#[allow(non_snake_case)]
#[component]
pub fn RegistryManager(hwid: String) -> Element {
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

    let mut selected_hive = use_signal(|| RegistryHive::CurrentUser);
    let mut current_path = use_signal(String::new);
    let path_input = use_signal(|| get_full_display_path(&RegistryHive::CurrentUser, ""));

    let mut subkeys = use_signal(Vec::<String>::new);
    let mut values = use_signal(Vec::<RegistryValue>::new);

    let mut is_loading = use_signal(|| false);
    let mut last_result_id = use_signal(|| 0i64);
    let mut status_msg = use_signal(|| "Ready".to_string());

    let expanded_paths = use_signal(|| {
        let mut set = HashSet::<(RegistryHive, String)>::new();
        set.insert((RegistryHive::CurrentUser, "".to_string()));
        set
    });
    let mut cached_subkeys = use_signal(HashMap::<(RegistryHive, String), Vec<String>>::new);

    // Modals visibility/states
    let mut show_new_key = use_signal(|| false);
    let mut show_new_value = use_signal(|| false);
    let mut editing_value = use_signal(|| None::<RegistryValue>);
    let mut edit_value_name = use_signal(String::new);
    let mut edit_value_type = use_signal(String::new);
    let mut edit_value_data = use_signal(String::new);

    let hwid_clone = hwid.clone();

    // Results Poller
    let poll_hwid = hwid.clone();
    use_future(move || {
        let poll_hwid = poll_hwid.clone();
        async move {
            loop {
                crate::sleep(std::time::Duration::from_secs(2)).await;
                if poll_hwid.is_empty() {
                    continue;
                }

                let url = format!(
                    "{}/api/clients/{}/results?plugin_id=8&since_id={}",
                    AuthState::api_url(),
                    poll_hwid,
                    *last_result_id.peek()
                );

                if let Some(client) = auth.api_client() {
                    if let Ok(resp) = client.get(&url).send().await {
                        if let Ok(results) = resp.json::<Vec<TaskResult>>().await {
                            for result in results {
                                if result.id > *last_result_id.peek() {
                                    last_result_id.set(result.id);
                                }

                                if let Some(data) = &result.data {
                                    if let Ok(registry_resp) =
                                        serde_json::from_value::<RegistryResponse>(data.clone())
                                    {
                                        match registry_resp {
                                            RegistryResponse::KeysAndValues { hive: resp_hive, path: resp_path, subkeys: s, values: v } => {
                                                // Cache the subkeys in-place
                                                cached_subkeys.write().insert((resp_hive.clone(), resp_path.clone()), s.clone());

                                                if resp_hive == selected_hive.peek().clone() && resp_path == current_path.peek().clone() {
                                                    subkeys.set(s);
                                                    values.set(v);
                                                    status_msg.set(format!(
                                                        "Loaded {} values",
                                                        values.peek().len()
                                                    ));
                                                }
                                            }
                                            RegistryResponse::Success { message } => {
                                                status_msg.set(format!("✓ {}", message));
                                                // Automatically refresh current key details
                                                do_navigate(
                                                    selected_hive.peek().clone(),
                                                    current_path.peek().clone(),
                                                    auth,
                                                    poll_hwid.clone(),
                                                    subkeys,
                                                    values,
                                                    path_input,
                                                    is_loading,
                                                    status_msg,
                                                );
                                            }
                                            RegistryResponse::Error(err) => {
                                                status_msg.set(format!("Error: {}", err));
                                            }
                                        }
                                    }
                                }
                                is_loading.set(false);
                            }
                        }
                    }
                }
            }
        }
    });

    let h = use_signal(move || hwid_clone.clone());

    // Initial load
    let init_hwid = hwid.clone();
    use_effect(move || {
        if !init_hwid.is_empty() {
            do_navigate(
                selected_hive(),
                current_path(),
                auth,
                init_hwid.clone(),
                subkeys,
                values,
                path_input,
                is_loading,
                status_msg,
            );
        }
    });

    rsx! {
        div {
            class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-transparent",
            document::Style { "{css_keyframes}" }
            
            RegistryToolbar {
                display_name,
                selected_hive,
                current_path,
                path_input,
                on_navigate: move |(hive, path): (RegistryHive, String)| {
                    selected_hive.set(hive.clone());
                    current_path.set(path.clone());
                    do_navigate(
                        hive,
                        path,
                        auth,
                        h(),
                        subkeys,
                        values,
                        path_input,
                        is_loading,
                        status_msg,
                    );
                },
                on_refresh: move |_| {
                    do_navigate(
                        selected_hive(),
                        current_path(),
                        auth,
                        h(),
                        subkeys,
                        values,
                        path_input,
                        is_loading,
                        status_msg,
                    );
                },
                on_new_key: move |_| {
                    show_new_key.set(true);
                },
                on_new_value: move |_| {
                    show_new_value.set(true);
                },
                on_error: move |err: String| {
                    status_msg.set(err);
                }
            }

            // Main Columns
            div {
                class: "flex-1 flex overflow-hidden bg-[#0a0a0f]",
                
                RegistryTree {
                    selected_hive,
                    current_path,
                    expanded_paths,
                    cached_subkeys,
                    on_navigate: move |(hive, path): (RegistryHive, String)| {
                        selected_hive.set(hive.clone());
                        current_path.set(path.clone());
                        do_navigate(
                            hive,
                            path,
                            auth,
                            h(),
                            subkeys,
                            values,
                            path_input,
                            is_loading,
                            status_msg,
                        );
                    },
                    on_lazy_load: move |(hive, path): (RegistryHive, String)| {
                        do_dispatch(
                            auth,
                            h(),
                            RegistryRequest::ListKeysAndValues { hive, path },
                            is_loading,
                            status_msg,
                        );
                    }
                }

                div {
                    style: "flex: 1; display: flex; flex-direction: column; overflow: hidden; position: relative;",
                    
                    if is_loading() && !values().is_empty() {
                        // Beautiful sliding glowing indicator at the top of the non-empty list
                        div {
                            class: "absolute top-0 left-0 right-0 h-[3px] z-10 overflow-hidden",
                            style: "background: rgba(255, 123, 36, 0.05);",
                            div {
                                class: "h-full bg-gradient-to-r from-transparent via-[var(--accent)] to-transparent",
                                style: "width: 40%; position: absolute; animation: premium-progress-bar 1.4s infinite linear; box-shadow: 0 0 8px var(--accent);",
                            }
                        }
                    }
                    
                    if is_loading() && values().is_empty() {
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
                                    "RETRIEVING REGISTRY VALUES"
                                }
                                span {
                                    style: "font-size: 9px; color: var(--text-muted); opacity: 0.7;",
                                    "Waiting for client response..."
                                }
                            }
                        }
                    }

                    RegistryValueList {
                        values,
                        on_edit: move |val: RegistryValue| {
                            let content = match &val.data {
                                RegistryValueData::String(s) => s.clone(),
                                RegistryValueData::ExpandString(s) => s.clone(),
                                RegistryValueData::MultiString(list) => list.join("\n"),
                                RegistryValueData::Dword(v) => v.to_string(),
                                RegistryValueData::Qword(v) => v.to_string(),
                                RegistryValueData::Binary(bytes) => {
                                    bytes.iter().map(|b| format!("{:02X}", b)).collect::<Vec<String>>().join(" ")
                                }
                                RegistryValueData::None => String::new(),
                            };
                            let v_type = match &val.data {
                                RegistryValueData::String(_) => "SZ",
                                RegistryValueData::ExpandString(_) => "EXPAND_SZ",
                                RegistryValueData::MultiString(_) => "MULTI_SZ",
                                RegistryValueData::Dword(_) => "DWORD",
                                RegistryValueData::Qword(_) => "QWORD",
                                RegistryValueData::Binary(_) => "BINARY",
                                RegistryValueData::None => "NONE",
                            };
                            edit_value_data.set(content);
                            edit_value_name.set(val.name.clone());
                            edit_value_type.set(v_type.to_string());
                            editing_value.set(Some(val));
                        },
                        on_delete: move |name: String| {
                            do_dispatch(
                                auth,
                                h(),
                                RegistryRequest::DeleteValue {
                                    hive: selected_hive(),
                                    path: current_path(),
                                    name,
                                },
                                is_loading,
                                status_msg,
                            );
                        }
                    }
                }
            }

            // New Key Dialog
            NewKeyDialog {
                show: show_new_key,
                on_create: move |name: String| {
                    do_dispatch(
                        auth,
                        h(),
                        RegistryRequest::CreateKey {
                            hive: selected_hive(),
                            path: current_path(),
                            name,
                        },
                        is_loading,
                        status_msg,
                    );
                }
            }

            // New Value Dialog
            NewValueDialog {
                show: show_new_value,
                on_create: move |(name, data): (String, RegistryValueData)| {
                    do_dispatch(
                        auth,
                        h(),
                        RegistryRequest::SetValue {
                            hive: selected_hive(),
                            path: current_path(),
                            name,
                            data,
                        },
                        is_loading,
                        status_msg,
                    );
                }
            }

            // Edit Value Dialog
            EditValueDialog {
                editing_value,
                edit_value_name,
                edit_value_type,
                edit_value_data,
                on_save: move |(old_name, new_name, data): (String, String, RegistryValueData)| {
                    let auth = auth.clone();
                    let h_clone = h();
                    let hive = selected_hive();
                    let path = current_path();
                    
                    spawn(async move {
                        if old_name != new_name {
                            if let Some(client) = auth.api_client() {
                                let _ = client
                                    .post(format!("{}/api/clients/{}/registry", AuthState::api_url(), h_clone))
                                    .json(&RegistryRequest::DeleteValue {
                                        hive: hive.clone(),
                                        path: path.clone(),
                                        name: old_name,
                                    })
                                    .send()
                                    .await;
                            }
                        }
                        
                        do_dispatch(
                            auth,
                            h_clone,
                            RegistryRequest::SetValue {
                                hive,
                                path,
                                name: new_name,
                                data,
                            },
                            is_loading,
                            status_msg,
                        );
                    });
                }
            }

            // Status Bar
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
                    span { "{status_msg.read().to_uppercase()}" }
                }
                span { "REGISTRY MANAGER" }
            }
            
            style {
                ".tree-node-btn:hover .tree-delete-btn {{ opacity: 0.6 !important; }}"
                ".tree-delete-btn:hover {{ opacity: 1 !important; color: #f87171 !important; }}"
            }
        }
    }
}
