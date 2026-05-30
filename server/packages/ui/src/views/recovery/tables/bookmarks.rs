use dioxus::prelude::*;
use shared::models::recovery::*;
use lucide_dioxus::Bookmark as LucideBookmark;
use crate::views::recovery::icons::BrowserIcon;

#[component]
pub fn BookmarksTable(data: ReadSignal<Vec<Bookmark>>, search_query: ReadSignal<String>, is_loading: ReadSignal<bool>) -> Element {
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.url.to_lowercase().contains(&q)
            || c.name.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 2fr 3fr; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "Title" }
            span { "URL" }
        }

        div {
            style: "flex: 1; overflow-y: auto;",
            if filtered.is_empty() {
                div {
                    style: "display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 10px; color: var(--text-muted); padding: 3rem;",
                    span {
                        class: if is_loading() { "animate-pulse" } else { "" },
                        style: "color: var(--accent); background: var(--accent-glow); padding: 12px; border-radius: 50%; display: flex; align-items: center; justify-content: center; border: 1px solid var(--border);",
                        LucideBookmark { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Extracting bookmarks..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No bookmarks recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, bkm)| {
                        let idx = *idx;

                        rsx! {
                            div {
                                key: "bkm-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 2fr 3fr; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(bkm.browser.clone())} }
                                    span { "{bkm.browser}" }
                                }

                                div {
                                    style: "color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem; font-weight: 500;",
                                    title: "{bkm.name}",
                                    "{bkm.name}"
                                }

                                div {
                                    style: "font-family: monospace; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                                    a {
                                        href: "{bkm.url}",
                                        target: "_blank",
                                        style: "text-decoration: none; color: inherit; hover:underline;",
                                        title: "{bkm.url}",
                                        "{bkm.url}"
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
