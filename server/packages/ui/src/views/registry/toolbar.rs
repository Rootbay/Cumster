use dioxus::prelude::*;
use shared::models::registry::RegistryHive;
use super::helpers::parse_display_path;
use lucide_dioxus::{Database, ArrowUp, RefreshCw, FolderPlus, Plus};

#[allow(non_snake_case)]
#[component]
pub fn RegistryToolbar(
    display_name: String,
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
            class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
            
            // Left Side: Icon, Name, Address Bar
            div {
                class: "flex items-center gap-2 flex-1 mr-4",
                Database { size: 13, style: "color: var(--accent);" }
                span { class: "text-xs font-medium text-[var(--text-primary)] whitespace-nowrap", "{display_name}" }
                
                div { class: "w-px h-4 bg-[var(--border-subtle)] mx-1" }
                
                // Address Bar
                input {
                    class: "flex-1 bg-[#1a1a1a] text-[10px] font-mono text-[var(--text-primary)] px-2 py-1 rounded border border-[var(--border-subtle)] outline-none focus:border-[var(--accent)] transition-colors min-w-[200px]",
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
            }

            // Right Side: Navigation & Actions
            div {
                class: "flex items-center gap-1",
                
                button {
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    style: if current_path().is_empty() { "opacity: 0.3; cursor: not-allowed;" } else { "" },
                    disabled: current_path().is_empty(),
                    title: "Up one level",
                    onclick: move |_| {
                        let path = current_path();
                        if let Some(pos) = path.rfind('\\') {
                            let parent = path[..pos].to_string();
                            on_navigate.call((selected_hive(), parent));
                        } else {
                            on_navigate.call((selected_hive(), String::new()));
                        }
                    },
                    ArrowUp { size: 13 }
                }
                
                button {
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    title: "Refresh",
                    onclick: move |_| { on_refresh.call(()); },
                    RefreshCw { size: 13 }
                }

                div { class: "w-px h-4 bg-[var(--border-subtle)] mx-1" }

                button {
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    title: "New Key",
                    onclick: move |_| { on_new_key.call(()); },
                    FolderPlus { size: 13 }
                }

                button {
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    title: "New Value",
                    onclick: move |_| { on_new_value.call(()); },
                    Plus { size: 13 }
                }
            }
        }
    }
}
