use crate::auth_state::AuthState;
use crate::views::{
    AudioManager, ClipboardManager, FileManager, OpenUrl, Options, RegistryManager, RemoteDesktop, Shell,
    TaskManager, Webcam, EnvManager, WindowWatcher, Recovery, Avnc,
};
use dioxus::prelude::*;
use lucide_dioxus::{Notebook, Settings2};
use shared::models::client::ClientInfo;

#[component]
pub fn NotesModal(
    mut show_notes_modal: Signal<bool>,
    notes_modal_hwid: Signal<String>,
    notes_modal_hostname: Signal<String>,
    mut notes_modal_text: Signal<String>,
    mut notes_modal_loading: Signal<bool>,
    mut notes_modal_saving: Signal<bool>,
) -> Element {
    let auth = use_context::<AuthState>();

    let hwid = notes_modal_hwid();
    use_future(move || {
        let hwid = hwid.clone();
        async move {
            notes_modal_loading.set(true);
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client
                    .get(format!("{}/api/clients/{}/notes", api_url, hwid))
                    .send()
                    .await
                {
                    #[derive(serde::Deserialize)]
                    struct NoteResponse {
                        note: String,
                    }
                    if let Ok(res) = resp.json::<NoteResponse>().await {
                        notes_modal_text.set(res.note);
                    }
                }
            }
            notes_modal_loading.set(false);
        }
    });

    rsx! {
        div {
            style: "position: fixed; inset: 0; background: rgba(0,0,0,0.6); backdrop-filter: blur(8px); z-index: 1000; display: flex; align-items: center; justify-content: center;",
            onclick: move |_| {
                if !notes_modal_saving() {
                    show_notes_modal.set(false);
                }
            },
            div {
                class: "glass context-menu-animate",
                style: "width: 500px; max-width: 90%; background: var(--surface-solid); border: 1px solid var(--border-subtle); border-radius: 2px; padding: 1.5rem; box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5), 0 10px 10px -5px rgba(0, 0, 0, 0.4); display: flex; flex-direction: column; gap: 1rem;",
                onclick: move |e| e.stop_propagation(),
                // Header
                div { style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid var(--border-subtle); padding-bottom: 0.75rem;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: var(--accent); display: flex; align-items: center;",
                            Notebook { size: 20 }
                        }
                        h3 { style: "margin: 0; font-size: 1.1rem; font-weight: 600; color: var(--text-primary); font-family: 'Inter', sans-serif;",
                            "Client Notes"
                        }
                    }
                    button {
                        style: "background: none; border: none; color: var(--text-secondary); cursor: pointer; font-size: 1.25rem; transition: color 0.15s; display: flex; align-items: center; justify-content: center; width: 24px; height: 24px; hover:color: var(--text-primary);",
                        onclick: move |_| {
                            if !notes_modal_saving() {
                                show_notes_modal.set(false);
                            }
                        },
                        "×"
                    }
                }

                // Subtitle
                div { style: "display: flex; flex-direction: column; gap: 2px;",
                    span { style: "font-weight: 500; color: var(--text-primary); font-size: 0.88rem;",
                        "Host: {notes_modal_hostname}"
                    }
                    span { style: "font-family: monospace; color: var(--text-secondary); font-size: 0.75rem;",
                        "HWID: {notes_modal_hwid}"
                    }
                }

                // Content
                if notes_modal_loading() {
                    div { style: "padding: 3rem 0; text-align: center; color: var(--accent); font-size: 0.88rem;",
                        "Loading notes..."
                    }
                } else {
                    div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                        label { style: "font-size: 0.78rem; font-weight: 600; color: var(--text-secondary); text-transform: uppercase; letter-spacing: 0.5px;",
                            "Note content"
                        }
                        textarea {
                            class: "premium-input",
                            style: "height: 180px; resize: none; padding: 0.75rem;",
                            placeholder: "Write something about this client...",
                            value: "{notes_modal_text}",
                            oninput: move |e| notes_modal_text.set(e.value().clone()),
                        }
                    }

                    // Actions
                    div { style: "display: flex; justify-content: flex-end; gap: 10px; margin-top: 0.5rem;",
                        button {
                            class: "btn-premium-secondary",
                            disabled: notes_modal_saving(),
                            onclick: move |_| {
                                show_notes_modal.set(false);
                            },
                            "Cancel"
                        }
                        button {
                            class: "btn-premium-primary",
                            disabled: notes_modal_saving(),
                            onclick: move |_| {
                                notes_modal_saving.set(true);
                                let hwid = notes_modal_hwid();
                                let text = notes_modal_text();
                                let api_url = AuthState::api_url();
                                if let Some(client) = auth.api_client() {
                                    spawn(async move {
                                        let _ = client
                                            .post(format!("{}/api/clients/{}/notes", api_url, hwid))
                                            .json(&serde_json::json!({ "note" : text }))
                                            .send()
                                            .await;
                                        notes_modal_saving.set(false);
                                        show_notes_modal.set(false);
                                    });
                                } else {
                                    notes_modal_saving.set(false);
                                }
                            },
                            if notes_modal_saving() {
                                "Saving..."
                            } else {
                                "Save Notes"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn GroupModal(
    mut show_group_modal: Signal<bool>,
    group_modal_hwid: Signal<String>,
    group_modal_hostname: Signal<String>,
    mut group_modal_text: Signal<String>,
    mut group_modal_saving: Signal<bool>,
    mut clients: Signal<Option<Vec<ClientInfo>>>,
) -> Element {
    let auth = use_context::<AuthState>();

    rsx! {
        div {
            style: "position: fixed; inset: 0; background: rgba(0,0,0,0.6); backdrop-filter: blur(8px); z-index: 1000; display: flex; align-items: center; justify-content: center;",
            onclick: move |_| {
                if !group_modal_saving() {
                    show_group_modal.set(false);
                }
            },
            div {
                class: "glass context-menu-animate",
                style: "width: 400px; max-width: 90%; background: var(--surface-solid); border: 1px solid var(--border-subtle); border-radius: 2px; padding: 1.5rem; box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5), 0 10px 10px -5px rgba(0, 0, 0, 0.4); display: flex; flex-direction: column; gap: 1rem;",
                onclick: move |e| e.stop_propagation(),
                // Header
                div { style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid var(--border-subtle); padding-bottom: 0.75rem;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: var(--accent); display: flex; align-items: center;",
                            Settings2 { size: 20 }
                        }
                        h3 { style: "margin: 0; font-size: 1.1rem; font-weight: 600; color: var(--text-primary); font-family: 'Inter', sans-serif;",
                            "Change Client Group"
                        }
                    }
                    button {
                        style: "background: none; border: none; color: var(--text-secondary); cursor: pointer; font-size: 1.25rem; transition: color 0.15s; display: flex; align-items: center; justify-content: center; width: 24px; height: 24px; hover:color: var(--text-primary);",
                        onclick: move |_| {
                            if !group_modal_saving() {
                                show_group_modal.set(false);
                            }
                        },
                        "×"
                    }
                }

                // Subtitle
                div { style: "display: flex; flex-direction: column; gap: 2px;",
                    span { style: "font-weight: 500; color: var(--text-primary); font-size: 0.88rem;",
                        "Host: {group_modal_hostname}"
                    }
                    span { style: "font-family: monospace; color: var(--text-secondary); font-size: 0.75rem;",
                        "HWID: {group_modal_hwid}"
                    }
                }

                // Content
                div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                    label { style: "font-size: 0.78rem; font-weight: 600; color: var(--text-secondary); text-transform: uppercase; letter-spacing: 0.5px;",
                        "Group Name"
                    }
                    input {
                        class: "premium-input",
                        style: "padding: 0.75rem;",
                        placeholder: "Enter group name...",
                        value: "{group_modal_text}",
                        oninput: move |e| group_modal_text.set(e.value().clone()),
                    }
                }

                // Actions
                div { style: "display: flex; justify-content: flex-end; gap: 10px; margin-top: 0.5rem;",
                    button {
                        class: "btn-premium-secondary",
                        disabled: group_modal_saving(),
                        onclick: move |_| {
                            show_group_modal.set(false);
                        },
                        "Cancel"
                    }
                    button {
                        class: "btn-premium-primary",
                        disabled: group_modal_saving(),
                        onclick: move |_| {
                            group_modal_saving.set(true);
                            let hwid = group_modal_hwid();
                            let text = group_modal_text();
                            let api_url = AuthState::api_url();
                            if let Some(client) = auth.api_client() {
                                spawn(async move {
                                    let res = client
                                        .post(format!("{}/api/clients/{}/group", api_url, hwid))
                                        .json(&serde_json::json!({ "group" : text }))
                                        .send()
                                        .await;
                                    if let Ok(response) = res {
                                        if response.status().is_success() {
                                            if let Some(ref mut list) = *clients.write() {
                                                if let Some(c) = list.iter_mut().find(|c| c.hwid == hwid) {
                                                    c.group = Some(text.clone());
                                                }
                                            }
                                        }
                                    }
                                    group_modal_saving.set(false);
                                    show_group_modal.set(false);
                                });
                            } else {
                                group_modal_saving.set(false);
                            }
                        },
                        if group_modal_saving() {
                            "Saving..."
                        } else {
                            "Save"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ViewModal(
    mut show_view_modal: Signal<bool>,
    view_modal_title: Signal<String>,
    view_modal_hwid: Signal<String>,
    view_modal_type: Signal<String>,
    selected_client_info: Signal<Option<ClientInfo>>,
) -> Element {
    let modal_width = if view_modal_type() == "audio" { "650px" } else { "1050px" };
    let modal_height = if view_modal_type() == "audio" { "450px" } else { "750px" };

    rsx! {
        div {
            style: "position: fixed; inset: 0; background: rgba(0, 0, 0, 0.65); backdrop-filter: blur(8px); display: flex; align-items: center; justify-content: center; z-index: 1000; padding: 2rem; box-sizing: border-box;",
            onclick: move |_| {
                show_view_modal.set(false);
            },
            div {
                class: "glass context-menu-animate",
                style: "width: {modal_width}; max-width: 95%; height: {modal_height}; max-height: 95%; background: var(--surface-solid); border: 1px solid var(--border-subtle); border-radius: 2px; display: flex; flex-direction: column; box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.6); position: relative; overflow: hidden;",
                onclick: move |e| {
                    e.stop_propagation();
                },

                button {
                    style: "position: absolute; top: 0.95rem; right: 1.5rem; background: transparent; border: none; color: var(--text-secondary); font-size: 1.75rem; cursor: pointer; transition: color 0.15s; hover:color: var(--text-primary); z-index: 1000;",
                    onclick: move |_| show_view_modal.set(false),
                    "×"
                }

                div {
                    style: "padding: 1.25rem 1.5rem; border-bottom: 1px solid var(--border-subtle); display: flex; align-items: center; gap: 8px; background: var(--surface-glass);",
                    span { id: "view-modal-title", style: "font-weight: 600; color: var(--text-primary); font-size: 0.95rem;", "{view_modal_title()}" }
                    span { style: "font-size: 0.75rem; color: var(--text-secondary); font-family: monospace;", "({view_modal_hwid()})" }
                }

                match view_modal_type().as_str() {
                    "options" => rsx! {
                        Options { hwid: view_modal_hwid() }
                    },
                    "shell" => rsx! {
                        Shell { hwid: view_modal_hwid() }
                    },
                    "remotedesktop" => rsx! {
                        RemoteDesktop { hwid: view_modal_hwid(), view_modal_title: Some(view_modal_title) }
                    },
                    "avnc" => rsx! {
                        Avnc { hwid: view_modal_hwid() }
                    },
                    "webcam" => rsx! {
                        Webcam { hwid: view_modal_hwid(), view_modal_title: Some(view_modal_title) }
                    },
                    "taskmanager" => rsx! {
                        TaskManager { hwid: view_modal_hwid() }
                    },
                    "envmanager" => rsx! {
                        EnvManager { hwid: view_modal_hwid() }
                    },
                    "filemanager" => rsx! {
                        FileManager { hwid: view_modal_hwid() }
                    },
                    "registry" => rsx! {
                        RegistryManager { hwid: view_modal_hwid() }
                    },
                    "clipboard" => rsx! {
                        ClipboardManager { hwid: view_modal_hwid() }
                    },
                    "audio" => rsx! {
                        AudioManager { hwid: view_modal_hwid() }
                    },
                    "openurl" => rsx! {
                        OpenUrl { hwid: view_modal_hwid() }
                    },
                    "windowwatcher" => rsx! {
                        WindowWatcher { hwid: view_modal_hwid() }
                    },
                    "recovery" => rsx! {
                        Recovery { hwid: view_modal_hwid() }
                    },
                    "keylogger" => rsx! {
                        crate::views::Keylogger { hwid: view_modal_hwid() }
                    },
                    "sysinfo" => rsx! {
                        if let Some(info) = selected_client_info.read().clone() {
                            div { style: "flex: 1; overflow-y: auto; padding: 1.5rem; background: transparent;",
                                crate::views::clients::sysinfo::SysInfoContent { info }
                            }
                        }
                    },
                    _ => rsx! { "Unknown view" }
                }
            }
        }
    }
}
