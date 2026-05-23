use dioxus::prelude::*;
use shared::models::registry::RegistryHive;
use super::helpers::parse_display_path;
use lucide_dioxus::{ArrowUp, RefreshCw, FolderPlus, Plus};

#[allow(non_snake_case)]
#[component]
pub fn RegistryToolbar(
    selected_hive: Signal<RegistryHive>,
    current_path: Signal<String>,
    mut path_input: Signal<String>,
    on_navigate: EventHandler<(RegistryHive, String)>,
    on_refresh: EventHandler<()>,
    on_new_key: EventHandler<()>,
    on_new_value: EventHandler<()>,
    on_error: EventHandler<String>,
) -> Element {
    rsx! {
        div {
            style: "display: flex; align-items: center; gap: 10px; padding: 10px 16px; background: rgba(30, 41, 59, 0.4); border-bottom: 1px solid rgba(255,255,255,0.06);",
            
            // Back Button (up one directory level)
            button {
                style: "background: rgba(255,255,255,0.05); border: 1px solid rgba(255,255,255,0.08); border-radius: 6px; color: #fff; width: 30px; height: 30px; display: flex; align-items: center; justify-content: center; cursor: pointer; transition: all 0.2s; hover:background: rgba(255,255,255,0.1);",
                disabled: current_path().is_empty(),
                onclick: move |_| {
                    let path = current_path();
                    if let Some(pos) = path.rfind('\\') {
                        let parent = path[..pos].to_string();
                        on_navigate.call((selected_hive(), parent));
                    } else {
                        on_navigate.call((selected_hive(), String::new()));
                    }
                },
                ArrowUp { size: 16 }
            }

            // Address Bar
            input {
                class: "premium-input premium-input-mono",
                style: "flex: 1; padding: 6px 12px; font-size: 13px; border-radius: 6px; box-sizing: border-box;",
                value: "{path_input}",
                oninput: move |e| path_input.set(e.value()),
                onkeypress: move |e| {
                    if e.key() == Key::Enter {
                        if let Some((hive, path)) = parse_display_path(&path_input()) {
                            on_navigate.call((hive, path));
                        } else {
                            on_error.call("Invalid registry path format".to_string());
                        }
                    }
                }
            }

            // Refresh Button
            button {
                style: "background: rgba(217, 119, 6, 0.12); border: 1px solid rgba(217, 119, 6, 0.22); border-radius: 6px; color: #d97706; padding: 6px 12px; cursor: pointer; transition: all 0.2s; font-weight: 500; display: flex; align-items: center; gap: 6px; hover:background: rgba(217, 119, 6, 0.22);",
                onclick: move |_| {
                    on_refresh.call(());
                },
                RefreshCw { size: 14 }
                "Refresh"
            }

            // New Key Button
            button {
                style: "background: rgba(34, 197, 94, 0.1); border: 1px solid rgba(34, 197, 94, 0.2); border-radius: 6px; color: #4ade80; padding: 6px 12px; cursor: pointer; transition: all 0.2s; font-weight: 500; display: flex; align-items: center; gap: 6px; hover:background: rgba(34, 197, 94, 0.2);",
                onclick: move |_| {
                    on_new_key.call(());
                },
                FolderPlus { size: 14 }
                "New Key"
            }

            // New Value Button
            button {
                style: "background: rgba(120, 113, 108, 0.16); border: 1px solid rgba(120, 113, 108, 0.22); border-radius: 6px; color: #a8a29e; padding: 6px 12px; cursor: pointer; transition: all 0.2s; font-weight: 500; display: flex; align-items: center; gap: 6px; hover:background: rgba(120, 113, 108, 0.22);",
                onclick: move |_| {
                    on_new_value.call(());
                },
                Plus { size: 14 }
                "New Value"
            }
        }
    }
}
