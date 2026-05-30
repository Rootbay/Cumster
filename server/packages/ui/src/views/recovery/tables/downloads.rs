use dioxus::prelude::*;
use shared::models::recovery::*;
use lucide_dioxus::{Download as LucideDownload, Clipboard, Check};
use crate::views::recovery::icons::BrowserIcon;
use crate::views::recovery::utils::use_clipboard;

#[component]
pub fn DownloadsTable(data: ReadSignal<Vec<Download>>, search_query: ReadSignal<String>, is_loading: ReadSignal<bool>) -> Element {
    let mut copier = use_clipboard();
    
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.path.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 2fr 3fr 100px; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "URL" }
            span { "Target Path" }
            span { style: "text-align: right;", "Size (Bytes)" }
        }

        div {
            style: "flex: 1; overflow-y: auto;",
            if filtered.is_empty() {
                div {
                    style: "display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 10px; color: var(--text-muted); padding: 3rem;",
                    span {
                        class: if is_loading() { "animate-pulse" } else { "" },
                        style: "color: var(--accent); background: var(--accent-glow); padding: 12px; border-radius: 50%; display: flex; align-items: center; justify-content: center; border: 1px solid var(--border);",
                        LucideDownload { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Extracting downloads..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No downloads recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, dl)| {
                        let idx = *idx;

                        rsx! {
                            div {
                                key: "dl-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 2fr 3fr 100px; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(dl.browser.clone())} }
                                    span { "{dl.browser}" }
                                }

                                div {
                                    style: "color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    a {
                                        href: "{dl.url}",
                                        target: "_blank",
                                        style: "text-decoration: none; color: inherit; hover:underline;",
                                        title: "{dl.url}",
                                        "{dl.url}"
                                    }
                                }

                                div {
                                    style: "display: flex; align-items: center; gap: 6px; font-family: monospace; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    span {
                                        title: "{dl.path}",
                                        style: "overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                                        "{dl.path}"
                                    }
                                    button {
                                        class: "copy-btn",
                                        style: "background: none; border: none; padding: 2px; color: var(--text-muted); display: inline-flex; align-items: center;",
                                        onclick: {
                                            let val_str = dl.path.clone();
                                            move |_| copier.copy(val_str.clone(), idx, "dl_val")
                                        },
                                        if (copier.copied_field)() == Some((idx, "dl_val")) {
                                            span { style: "color: #34d399;", Check { size: 12 } }
                                        } else {
                                            span { Clipboard { size: 12 } }
                                        }
                                    }
                                }

                                div {
                                    style: "text-align: right; color: var(--text); font-weight: 500;",
                                    "{dl.total_bytes}"
                                }
                            }
                        }
                    })
                }
            }
        }
    }
}
