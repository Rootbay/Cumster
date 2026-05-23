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
    rsx! {
        div { style: "flex:1;display:flex;flex-direction:column;overflow:hidden;background:#1e1e1e;",
            // Column headers
            div { style: "display:grid;grid-template-columns:minmax(0,2fr) 100px 140px 100px;padding:0 16px;border-bottom:1px solid #333;background:#252525;",
                div { style: "padding:8px 4px;font-size:12px;color:#999;font-weight:600;", "Name" }
                div { style: "padding:8px 4px;font-size:12px;color:#999;font-weight:600;text-align:right;", "Size" }
                div { style: "padding:8px 4px;font-size:12px;color:#999;font-weight:600;", "Type" }
                div { style: "padding:8px 4px;font-size:12px;color:#999;font-weight:600;text-align:right;", "Modified" }
            }
            // File rows
            div { style: "flex:1;overflow-y:auto;position:relative;",
                if is_loading() && !entries().is_empty() {
                    div { style: "position:absolute;top:0;left:0;right:0;height:3px;background:#0078d4;animation:pulse-bar 1.5s infinite;",
                        style {
                            r#"
                            @keyframes pulse-bar {{
                                0%, 100% {{ opacity: 0.3; }}
                                50% {{ opacity: 1; }}
                            }}
                            "#
                        }
                    }
                }
                if entries().is_empty() && !is_loading() {
                    div { style: "display:flex;flex-direction:column;align-items:center;justify-content:center;height:100%;color:#666;",
                        div { style: "font-size:48px;margin-bottom:12px;opacity:0.4;", "📂" }
                        div { style: "font-size:14px;", "This folder is empty" }
                        div { style: "font-size:12px;margin-top:4px;color:#555;", "Browse to a directory to view its contents" }
                    }
                }
                if entries().is_empty() && is_loading() {
                    div { style: "display:flex;align-items:center;justify-content:center;height:100%;color:#999;",
                        div { style: "display:flex;align-items:center;gap:8px;",
                            span { style: "animation:spin 1s linear infinite;display:inline-block;", "⟳" }
                            "Loading..."
                        }
                    }
                }
                for (idx, entry) in entries().iter().enumerate() {
                    {
                        let is_sel = selected_idx() == Some(idx);
                        let icon = file_icon(entry);
                        let bg = if is_sel { "background:#0078d4;color:#fff;" } else { "" };
                        let name = entry.name.clone();
                        let size = if entry.is_dir { String::new() } else { fmt_size(entry.size) };
                        let type_label = file_type_label(entry);
                        let date = fmt_date(entry.modified);
                        let entry_path = entry.path.clone();
                        let entry_is_dir = entry.is_dir;
                        let ctx_entry_clone = entry.clone();

                        rsx! {
                            div {
                                style: "display:grid;grid-template-columns:minmax(0,2fr) 100px 140px 100px;padding:0 16px;cursor:pointer;border-bottom:1px solid #2a2a2a;{bg}",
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
                                div { style: "padding:6px 4px;display:flex;align-items:center;gap:8px;overflow:hidden;",
                                    span { style: "font-size:16px;flex-shrink:0;", "{icon}" }
                                    span { style: "overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:13px;", "{name}" }
                                }
                                div { style: "padding:6px 4px;text-align:right;color:#aaa;font-size:12px;display:flex;align-items:center;justify-content:flex-end;", "{size}" }
                                div { style: "padding:6px 4px;color:#999;font-size:12px;display:flex;align-items:center;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;", "{type_label}" }
                                div { style: "padding:6px 4px;text-align:right;color:#888;font-size:12px;display:flex;align-items:center;justify-content:flex-end;", "{date}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
