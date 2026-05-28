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
    notes_modal_loading: Signal<bool>,
    mut notes_modal_saving: Signal<bool>,
) -> Element {
    let auth = use_context::<AuthState>();

    rsx! {
        div {
            style: "position: fixed; inset: 0; background: rgba(0,0,0,0.6); backdrop-filter: blur(4px); z-index: 1000; display: flex; align-items: center; justify-content: center;",
            onclick: move |_| {
                if !notes_modal_saving() {
                    show_notes_modal.set(false);
                }
            },
            div {
                class: "glass",
                style: "width: 500px; max-width: 90%; background: rgba(15, 23, 42, 0.85); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 16px; padding: 1.5rem; box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5), 0 10px 10px -5px rgba(0, 0, 0, 0.4); display: flex; flex-direction: column; gap: 1rem;",
                onclick: move |e| e.stop_propagation(),
                // Header
                div { style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid rgba(255, 255, 255, 0.1); padding-bottom: 0.75rem;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: #d97706; display: flex; align-items: center;",
                            Notebook { size: 22 }
                        }
                        h3 { style: "margin: 0; font-size: 1.2rem; font-weight: 600; color: #f8fafc; font-family: 'Inter', sans-serif;",
                            "Client Notes"
                        }
                    }
                    button {
                        style: "background: none; border: none; color: #94a3b8; cursor: pointer; font-size: 1.25rem; transition: color 0.15s; display: flex; align-items: center; justify-content: center; width: 24px; height: 24px; border-radius: 50%; hover:background: rgba(255,255,255,0.05);",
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
                    span { style: "font-weight: 500; color: #cbd5e1; font-size: 0.9rem;",
                        "Host: {notes_modal_hostname}"
                    }
                    span { style: "font-family: monospace; color: #64748b; font-size: 0.75rem;",
                        "HWID: {notes_modal_hwid}"
                    }
                }

                // Content
                if notes_modal_loading() {
                    div { style: "padding: 3rem 0; text-align: center; color: #d97706;",
                        "Loading notes..."
                    }
                } else {
                    div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                        label { style: "font-size: 0.8rem; font-weight: 600; color: #94a3b8; text-transform: uppercase; letter-spacing: 0.5px;",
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
                            style: "padding: 0.5rem 1rem; border-radius: 6px; background: rgba(255,255,255,0.05); color: #cbd5e1; border: 1px solid rgba(255,255,255,0.05); cursor: pointer; transition: all 0.15s; font-weight: 500;",
                            disabled: notes_modal_saving(),
                            onclick: move |_| {
                                show_notes_modal.set(false);
                            },
                            "Cancel"
                        }
                        button {
                            style: "padding: 0.5rem 1rem; border-radius: 6px; background: #d97706; color: white; border: none; cursor: pointer; transition: all 0.15s; font-weight: 500; display: flex; align-items: center; gap: 6px;",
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
            style: "position: fixed; inset: 0; background: rgba(0,0,0,0.6); backdrop-filter: blur(4px); z-index: 1000; display: flex; align-items: center; justify-content: center;",
            onclick: move |_| {
                if !group_modal_saving() {
                    show_group_modal.set(false);
                }
            },
            div {
                class: "glass",
                style: "width: 400px; max-width: 90%; background: rgba(15, 23, 42, 0.85); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 16px; padding: 1.5rem; box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5), 0 10px 10px -5px rgba(0, 0, 0, 0.4); display: flex; flex-direction: column; gap: 1rem;",
                onclick: move |e| e.stop_propagation(),
                // Header
                div { style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid rgba(255, 255, 255, 0.1); padding-bottom: 0.75rem;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: #fbbf24; display: flex; align-items: center;",
                            Settings2 { size: 22 }
                        }
                        h3 { style: "margin: 0; font-size: 1.2rem; font-weight: 600; color: #f8fafc; font-family: 'Inter', sans-serif;",
                            "Change Client Group"
                        }
                    }
                    button {
                        style: "background: none; border: none; color: #94a3b8; cursor: pointer; font-size: 1.25rem; transition: color 0.15s; display: flex; align-items: center; justify-content: center; width: 24px; height: 24px; border-radius: 50%; hover:background: rgba(255,255,255,0.05);",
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
                    span { style: "font-weight: 500; color: #cbd5e1; font-size: 0.9rem;",
                        "Host: {group_modal_hostname}"
                    }
                    span { style: "font-family: monospace; color: #64748b; font-size: 0.75rem;",
                        "HWID: {group_modal_hwid}"
                    }
                }

                // Content
                div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                    label { style: "font-size: 0.8rem; font-weight: 600; color: #94a3b8; text-transform: uppercase; letter-spacing: 0.5px;",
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
                        style: "padding: 0.5rem 1rem; border-radius: 6px; background: rgba(255,255,255,0.05); color: #cbd5e1; border: 1px solid rgba(255,255,255,0.05); cursor: pointer; transition: all 0.15s; font-weight: 500;",
                        disabled: group_modal_saving(),
                        onclick: move |_| {
                            show_group_modal.set(false);
                        },
                        "Cancel"
                    }
                    button {
                        style: "padding: 0.5rem 1rem; border-radius: 6px; background: #d97706; color: white; border: none; cursor: pointer; transition: all 0.15s; font-weight: 500; display: flex; align-items: center; gap: 6px;",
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
) -> Element {
    let modal_width = if view_modal_type() == "audio" { "650px" } else { "1050px" };
    let modal_height = if view_modal_type() == "audio" { "450px" } else { "750px" };

    rsx! {
        div {
            style: "position: fixed; inset: 0; background: rgba(2, 6, 23, 0.7); backdrop-filter: blur(10px); display: flex; align-items: center; justify-content: center; z-index: 1000; padding: 2rem; box-sizing: border-box;",
            onclick: move |_| {
                show_view_modal.set(false);
            },
            div {
                style: "width: {modal_width}; max-width: 95%; height: {modal_height}; max-height: 95%; background: #0b0f19; border: 1px solid rgba(255,255,255,0.06); border-radius: 16px; display: flex; flex-direction: column; box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.5); position: relative; overflow: hidden;",
                onclick: move |e| {
                    e.stop_propagation();
                },

                button {
                    style: "position: absolute; top: 0.95rem; right: 1.5rem; background: transparent; border: none; color: #64748b; font-size: 1.75rem; cursor: pointer; transition: color 0.15s; hover:color: #f8fafc; z-index: 1000;",
                    onclick: move |_| show_view_modal.set(false),
                    "×"
                }

                div {
                    style: "padding: 1.25rem 1.5rem; border-bottom: 1px solid rgba(255,255,255,0.05); display: flex; align-items: center; gap: 8px; background: rgba(15, 23, 42, 0.4);",
                    span { id: "view-modal-title", style: "font-weight: 600; color: #f8fafc; font-size: 0.95rem;", "{view_modal_title()}" }
                    span { style: "font-size: 0.75rem; color: #64748b; font-family: monospace;", "({view_modal_hwid()})" }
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
                    _ => rsx! { "Unknown view" }
                }
            }
        }
    }
}
