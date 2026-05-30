use dioxus::prelude::*;
use shared::models::recovery::*;
use lucide_dioxus::{FileText, Clipboard, Check};
use crate::views::recovery::icons::BrowserIcon;
use crate::views::recovery::utils::use_clipboard;

#[component]
pub fn AutofillTable(data: ReadSignal<Vec<Autofill>>, search_query: ReadSignal<String>, is_loading: ReadSignal<bool>) -> Element {
    let mut copier = use_clipboard();
    
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.name.to_lowercase().contains(&q)
            || c.value.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 2fr 3fr 80px; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "Field Name" }
            span { "Value" }
            span { style: "text-align: right;", "Actions" }
        }

        div {
            style: "flex: 1; overflow-y: auto;",
            if filtered.is_empty() {
                div {
                    style: "display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 10px; color: var(--text-muted); padding: 3rem;",
                    span {
                        class: if is_loading() { "animate-pulse" } else { "" },
                        style: "color: var(--accent); background: var(--accent-glow); padding: 12px; border-radius: 50%; display: flex; align-items: center; justify-content: center; border: 1px solid var(--border);",
                        FileText { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Extracting autofill form history..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No autofill data recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, field)| {
                        let idx = *idx;

                        rsx! {
                            div {
                                key: "auto-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 2fr 3fr 80px; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(field.browser.clone())} }
                                    span { "{field.browser}" }
                                }

                                div {
                                    style: "color: var(--accent); font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    "{field.name}"
                                }

                                div {
                                    style: "color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    "{field.value}"
                                }

                                div {
                                    style: "display: flex; justify-content: flex-end;",
                                    button {
                                        class: "copy-btn",
                                        style: "background: none; border: none; padding: 4px 8px; color: var(--text-muted); display: inline-flex; align-items: center; border-radius: 4px; hover:background: rgba(255,255,255,0.04);",
                                        onclick: {
                                            let val_str = field.value.clone();
                                            move |_| copier.copy(val_str.clone(), idx, "auto_val")
                                        },
                                        if (copier.copied_field)() == Some((idx, "auto_val")) {
                                            span { style: "color: #34d399;", Check { size: 14 } }
                                        } else {
                                            span { Clipboard { size: 14 } }
                                        }
                                    }
                                }
                            }
                        }
                    })
                }
            }
        }
    }
}
