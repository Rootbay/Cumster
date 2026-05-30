use dioxus::prelude::*;
use shared::models::recovery::*;
use lucide_dioxus::Puzzle;
use crate::views::recovery::icons::BrowserIcon;

#[component]
pub fn ExtensionsTable(data: ReadSignal<Vec<Extension>>, search_query: ReadSignal<String>, is_loading: ReadSignal<bool>) -> Element {
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.name.to_lowercase().contains(&q)
            || c.description.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 2fr 100px 3fr; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "Extension Name" }
            span { "Version" }
            span { "Description" }
        }

        div {
            style: "flex: 1; overflow-y: auto;",
            if filtered.is_empty() {
                div {
                    style: "display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 10px; color: var(--text-muted); padding: 3rem;",
                    span {
                        class: if is_loading() { "animate-pulse" } else { "" },
                        style: "color: var(--accent); background: var(--accent-glow); padding: 12px; border-radius: 50%; display: flex; align-items: center; justify-content: center; border: 1px solid var(--border);",
                        Puzzle { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Extracting extensions..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No extensions recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, ext)| {
                        let idx = *idx;

                        rsx! {
                            div {
                                key: "ext-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 2fr 100px 3fr; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(ext.browser.clone())} }
                                    span { "{ext.browser}" }
                                }

                                div {
                                    style: "color: var(--text); font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    title: "{ext.name}",
                                    "{ext.name}"
                                }

                                div {
                                    style: "font-family: monospace; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    "{ext.version}"
                                }

                                div {
                                    style: "color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                                    title: "{ext.description}",
                                    "{ext.description}"
                                }
                            }
                        }
                    })
                }
            }
        }
    }
}
