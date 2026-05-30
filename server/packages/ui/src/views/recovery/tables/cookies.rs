use dioxus::prelude::*;
use std::collections::HashSet;
use shared::models::recovery::*;
use lucide_dioxus::{Cookie as LucideCookie, Eye, EyeOff, Check, Clipboard};
use crate::views::recovery::icons::BrowserIcon;
use crate::views::recovery::utils::use_clipboard;

#[component]
pub fn CookiesTable(data: ReadSignal<Vec<Cookie>>, search_query: ReadSignal<String>, is_loading: ReadSignal<bool>) -> Element {
    let mut copier = use_clipboard();
    let mut revealed_passwords = use_signal(HashSet::<usize>::new);
    
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.host.to_lowercase().contains(&q)
            || c.name.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 2.5fr 2fr 3fr 100px; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "Host" }
            span { "Name" }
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
                        LucideCookie { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Waiting for client to upload recovered session cookies..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No session cookies recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, cookie)| {
                        let idx = *idx;
                        let is_revealed = revealed_passwords().contains(&(idx));
                        let display_value = if is_revealed {
                            cookie.value.clone()
                        } else {
                            let v = cookie.value.clone();
                            if v.len() > 8 {
                                format!("{}••••••••", &v[0..8])
                            } else {
                                "••••••••".to_string()
                            }
                        };

                        rsx! {
                            div {
                                key: "cookie-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 2.5fr 2fr 3fr 100px; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(cookie.browser.clone())} }
                                    span { "{cookie.browser}" }
                                }

                                div {
                                    style: "font-family: monospace; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    "{cookie.host}"
                                }

                                div {
                                    style: "display: flex; align-items: center; gap: 6px; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    span {
                                        title: "{cookie.name}",
                                        style: "overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                                        "{cookie.name}"
                                    }
                                }

                                div {
                                    style: "display: flex; align-items: center; gap: 6px; font-family: monospace; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    span {
                                        title: if is_revealed { cookie.value.clone() } else { "".to_string() },
                                        style: if is_revealed { "color: var(--text); font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;" } else { "letter-spacing: 0.05em; opacity: 0.7;" },
                                        "{display_value}"
                                    }
                                    button {
                                        class: "copy-btn",
                                        style: "background: none; border: none; padding: 2px; color: var(--text-muted); display: inline-flex; align-items: center; margin-left: auto;",
                                        onclick: {
                                            let val_str = cookie.value.clone();
                                            move |_| copier.copy(val_str.clone(), idx, "cookie_val")
                                        },
                                        if (copier.copied_field)() == Some((idx, "cookie_val")) {
                                            span { style: "color: #34d399;", Check { size: 12 } }
                                        } else {
                                            span { Clipboard { size: 12 } }
                                        }
                                    }
                                }

                                div {
                                    style: "display: flex; justify-content: flex-end;",
                                    button {
                                        class: "reveal-btn",
                                        style: "background: none; border: none; padding: 4px 8px; color: var(--text-muted); display: inline-flex; align-items: center; border-radius: 4px; hover:background: rgba(255,255,255,0.04);",
                                        title: if is_revealed { "Hide Value" } else { "Reveal Value" },
                                        onclick: move |_| {
                                            let key = idx;
                                            let mut revs = revealed_passwords.peek().clone();
                                            if revs.contains(&key) {
                                                revs.remove(&key);
                                            } else {
                                                revs.insert(key);
                                            }
                                            revealed_passwords.set(revs);
                                        },
                                        if is_revealed {
                                            EyeOff { size: 14 }
                                        } else {
                                            Eye { size: 14 }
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
