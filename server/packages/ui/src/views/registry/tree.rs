use dioxus::prelude::*;
use shared::models::registry::RegistryHive;
use std::collections::{HashSet, HashMap};
use super::helpers::add_subkeys_recursive;
use lucide_dioxus::{Database, Folder, FolderOpen, ChevronDown, ChevronRight};

#[allow(non_snake_case)]
#[component]
pub fn RegistryTree(
    selected_hive: Signal<RegistryHive>,
    current_path: Signal<String>,
    mut expanded_paths: Signal<HashSet<(RegistryHive, String)>>,
    cached_subkeys: Signal<HashMap<(RegistryHive, String), Vec<String>>>,
    on_navigate: EventHandler<(RegistryHive, String)>,
    on_lazy_load: EventHandler<(RegistryHive, String)>,
) -> Element {
    let mut nodes = Vec::new();
    let hives = [
        (RegistryHive::ClassesRoot, "HKEY_CLASSES_ROOT"),
        (RegistryHive::CurrentUser, "HKEY_CURRENT_USER"),
        (RegistryHive::LocalMachine, "HKEY_LOCAL_MACHINE"),
        (RegistryHive::Users, "HKEY_USERS"),
        (RegistryHive::CurrentConfig, "HKEY_CURRENT_CONFIG"),
    ];
    
    let expanded = expanded_paths.read().clone();
    let cache = cached_subkeys.read().clone();
    
    for (hive, hive_name) in hives {
        let is_expanded = expanded.contains(&(hive.clone(), "".to_string()));
        let is_selected = selected_hive() == hive && current_path().is_empty();
        
        nodes.push((hive.clone(), "".to_string(), hive_name.to_string(), 0, is_expanded, is_selected));
        
        if is_expanded {
            add_subkeys_recursive(
                &hive,
                "",
                1,
                &expanded,
                &cache,
                &selected_hive(),
                &current_path(),
                &mut nodes,
            );
        }
    }

    rsx! {
        // Left Column: Hives & Keys Tree list
        div {
            class: "w-[240px] bg-[var(--surface-glass)] border-r border-[var(--border-subtle)] py-3 overflow-y-auto flex-shrink-0 flex flex-col gap-1 user-select-none",
            div {
                class: "px-4 pb-1.5 text-[10px] text-[var(--text-secondary)] uppercase tracking-wider font-semibold",
                "Registry Tree"
            }
            for (hive, path, name, depth, is_expanded, is_selected) in nodes {
                {
                    let hive_toggle = hive.clone();
                    let path_toggle = path.clone();
                    let hive_nav = hive.clone();
                    let path_nav = path.clone();
                    
                    rsx! {
                        button {
                            key: "{hive:?}\\{path}\\{name}",
                            class: "tree-node-btn",
                            style: format!(
                                "display: flex; align-items: center; gap: 6px; width: calc(100% - {}px); padding: 5px 8px; border: none; background: {}; color: {}; cursor: pointer; font-size: 12px; text-align: left; border-radius: 4px; transition: all 0.15s; font-weight: 500; font-family: 'Inter', sans-serif; white-space: nowrap; margin-left: {}px; overflow: hidden; text-overflow: ellipsis;",
                                depth * 8,
                                if is_selected { "var(--accent-dim)" } else { "transparent" },
                                if is_selected { "var(--accent)" } else { "var(--text-secondary)" },
                                depth * 8
                            ),
                            onclick: move |_| {
                                // Auto expand on click/navigation
                                let mut paths = expanded_paths.read().clone();
                                if !paths.contains(&(hive_nav.clone(), path_nav.clone())) {
                                    paths.insert((hive_nav.clone(), path_nav.clone()));
                                    expanded_paths.set(paths);
                                    
                                    // Lazy load if not cached
                                    if !cached_subkeys.read().contains_key(&(hive_nav.clone(), path_nav.clone())) {
                                        on_lazy_load.call((hive_nav.clone(), path_nav.clone()));
                                    }
                                }
                                
                                on_navigate.call((hive_nav.clone(), path_nav.clone()));
                            },
                            
                            // Expand/collapse Toggle chevron
                            span {
                                style: "font-size: 10px; width: 14px; height: 14px; display: inline-flex; align-items: center; justify-content: center; cursor: pointer; border-radius: 2px; hover:bg-[var(--surface-hover)];",
                                onclick: move |e| {
                                    e.stop_propagation(); // Don't trigger navigation!
                                    let mut paths = expanded_paths.read().clone();
                                    if paths.contains(&(hive_toggle.clone(), path_toggle.clone())) {
                                        paths.remove(&(hive_toggle.clone(), path_toggle.clone()));
                                        expanded_paths.set(paths);
                                    } else {
                                        paths.insert((hive_toggle.clone(), path_toggle.clone()));
                                        expanded_paths.set(paths);
                                        
                                        // Request keys in background if not loaded
                                        if !cached_subkeys.read().contains_key(&(hive_toggle.clone(), path_toggle.clone())) {
                                            on_lazy_load.call((hive_toggle.clone(), path_toggle.clone()));
                                        }
                                    }
                                },
                                if is_expanded {
                                    ChevronDown { size: 10, class: "opacity-60" }
                                } else {
                                    ChevronRight { size: 10, class: "opacity-60" }
                                }
                            }
                            
                            // Icon instead of Emojis
                            if path.is_empty() {
                                Database { size: 13, class: "opacity-80 flex-shrink-0 text-[var(--accent)]" }
                            } else if is_expanded {
                                FolderOpen { size: 13, class: "opacity-80 flex-shrink-0 text-[var(--accent)]" }
                            } else {
                                Folder { size: 13, class: "opacity-80 flex-shrink-0 text-[var(--accent)]" }
                            }
                            
                            // Name
                            span { style: "overflow: hidden; text-overflow: ellipsis;", "{name}" }
                        }
                    }
                }
            }
        }
    }
}
