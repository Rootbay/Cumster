use dioxus::prelude::*;
use shared::models::filemanager::FileEntry;
use super::helpers::{fmt_size, fmt_date, file_type_label, file_icon};

#[component]
pub fn FileList(
    entries: Signal<Vec<FileEntry>>,
    is_loading: Signal<bool>,
    selected_idx: Signal<Option<usize>>,
    ctx_show: Signal<bool>,
    ctx_x: Signal<f64>,
    ctx_y: Signal<f64>,
    ctx_entry: Signal<Option<FileEntry>>,
    on_navigate: EventHandler<String>,
) -> Element {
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

    rsx! {
        div { class: "flex-1 flex flex-col overflow-hidden bg-transparent",
            // Column headers
            div { class: "grid grid-cols-[minmax(0,2fr)_100px_140px_100px] px-4 border-b border-[var(--border-subtle)] bg-[var(--surface-glass)]",
                div { class: "py-2 px-1 text-[11px] uppercase tracking-wider font-semibold text-[var(--text-secondary)]", "Name" }
                div { class: "py-2 px-1 text-[11px] uppercase tracking-wider font-semibold text-[var(--text-secondary)] text-right", "Size" }
                div { class: "py-2 px-1 text-[11px] uppercase tracking-wider font-semibold text-[var(--text-secondary)]", "Type" }
                div { class: "py-2 px-1 text-[11px] uppercase tracking-wider font-semibold text-[var(--text-secondary)] text-right", "Modified" }
            }
            // File rows
            div { class: "flex-1 overflow-y-auto relative",
                document::Style { "{css_keyframes}" }
                
                if is_loading() && !entries().is_empty() {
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
                if entries().is_empty() && !is_loading() {
                    div { class: "flex flex-col items-center justify-center h-full text-[var(--text-secondary)]",
                        div { class: "text-4xl mb-3 opacity-40", "📂" }
                        div { class: "text-sm", "This folder is empty" }
                        div { class: "text-xs mt-1 text-[var(--text-muted)]", "Browse to a directory to view its contents" }
                    }
                }
                if entries().is_empty() && is_loading() {
                    // Premium Glassmorphic Glowing Loader overlay
                    div {
                        class: "flex flex-col items-center justify-center h-full gap-3 text-[var(--text-secondary)]",
                        style: "background: rgba(10, 11, 14, 0.4); backdrop-filter: blur(4px);",
                        
                        // Outer glowing spinner (much smaller: 24px)
                        div {
                            style: "position: relative; width: 24px; height: 24px; display: flex; align-items: center; justify-content: center;",
                            
                            // Glowing accent track (2px border for elegant thickness)
                            div {
                                style: "position: absolute; width: 100%; height: 100%; border: 2px solid rgba(255, 123, 36, 0.1); border-top-color: var(--accent); border-radius: 50%; animation: premium-spin 0.8s infinite linear; box-shadow: 0 0 8px rgba(255, 123, 36, 0.12);"
                            }
                        }
                        
                        // Descriptive typography
                        div {
                            class: "flex flex-col items-center gap-1",
                            span {
                                style: "font-size: 11px; font-weight: 700; color: var(--text-primary); letter-spacing: 0.8px; animation: premium-fade 1.5s infinite ease-in-out;",
                                "RETRIEVING REMOTE DIRECTORY"
                            }
                            span {
                                style: "font-size: 9px; color: var(--text-muted); opacity: 0.7;",
                                "Waiting for client response..."
                            }
                        }
                    }
                }
                for (idx, entry) in entries().iter().enumerate() {
                    {
                        let is_sel = selected_idx() == Some(idx);
                        let icon = file_icon(entry);
                        let bg = if is_sel { "bg-[var(--accent-dim)] text-[var(--accent)]" } else { "hover:bg-[var(--surface-hover)] text-[var(--text-primary)]" };
                        let name = entry.name.clone();
                        let size = if entry.is_dir { String::new() } else { fmt_size(entry.size) };
                        let type_label = file_type_label(entry);
                        let date = fmt_date(entry.modified);
                        let entry_path = entry.path.clone();
                        let entry_is_dir = entry.is_dir;
                        let ctx_entry_clone = entry.clone();

                        rsx! {
                            div {
                                class: "grid grid-cols-[minmax(0,2fr)_100px_140px_100px] px-4 cursor-pointer border-b border-[var(--border-subtle)] transition-colors {bg}",
                                onclick: move |e: Event<MouseData>| {
                                    e.stop_propagation();
                                    selected_idx.set(Some(idx));
                                    ctx_show.set(false);
                                },
                                oncontextmenu: {
                                    let ce = ctx_entry_clone.clone();
                                    move |e: Event<MouseData>| {
                                        e.prevent_default();
                                        e.stop_propagation();
                                        selected_idx.set(Some(idx));
                                        ctx_entry.set(Some(ce.clone()));
                                        let coords = e.page_coordinates();
                                        ctx_x.set(coords.x);
                                        ctx_y.set(coords.y);
                                        ctx_show.set(true);
                                    }
                                },
                                ondoubleclick: {
                                    let path = entry_path.clone();
                                    move |_| {
                                        if entry_is_dir { on_navigate.call(path.clone()); }
                                    }
                                },
                                div { class: "py-1.5 px-1 flex items-center gap-2 overflow-hidden",
                                    span { class: "text-base flex-shrink-0 opacity-80", "{icon}" }
                                    span { class: "overflow-hidden text-ellipsis whitespace-nowrap text-[13px] font-medium", "{name}" }
                                }
                                div { class: "py-1.5 px-1 text-right text-[12px] opacity-70 flex items-center justify-end", "{size}" }
                                div { class: "py-1.5 px-1 text-[12px] opacity-70 flex items-center overflow-hidden text-ellipsis whitespace-nowrap", "{type_label}" }
                                div { class: "py-1.5 px-1 text-right text-[12px] opacity-70 flex items-center justify-end", "{date}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
