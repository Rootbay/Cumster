use dioxus::prelude::*;
use std::collections::HashSet;
use shared::models::recovery::*;
use shared::models::recovery::History as BrowserHistory;
use lucide_dioxus::{
    Key, Eye, EyeOff, Check, Clipboard, Clock, FileText, Puzzle, Database,
    Cookie as LucideCookie,
    CreditCard as LucideCreditCard,
    Bookmark as LucideBookmark,
    Download as LucideDownload
};
use crate::views::recovery::icons::BrowserIcon;
use crate::views::recovery::utils::use_clipboard;

#[component]
pub fn LoginsTable(data: ReadOnlySignal<Vec<Credential>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
    let mut copier = use_clipboard();
    let mut revealed_passwords = use_signal(HashSet::<usize>::new);
    
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.url.to_lowercase().contains(&q)
            || c.username.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 2fr 2fr 2fr 80px; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "URL / Host" }
            span { "Username" }
            span { "Password" }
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
                        Key { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Waiting for client to upload recovered credentials..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No logins recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, cred)| {
                        let idx = *idx;
                        let is_revealed = revealed_passwords().contains(&idx);
                        let display_pass = if is_revealed {
                            cred.password.clone()
                        } else {
                            "••••••••".to_string()
                        };

                        rsx! {
                            div {
                                key: "login-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 2fr 2fr 2fr 80px; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(cred.browser.clone())} }
                                    span { "{cred.browser}" }
                                }

                                div {
                                    style: "font-family: monospace; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    a {
                                        href: "{cred.url}",
                                        target: "_blank",
                                        style: "text-decoration: none; color: inherit; hover:underline;",
                                        title: "{cred.url}",
                                        "{cred.url}"
                                    }
                                }

                                div {
                                    style: "display: flex; align-items: center; gap: 6px; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    span {
                                        title: "{cred.username}",
                                        style: "overflow: hidden; text-overflow: ellipsis; white-space: nowrap;",
                                        "{cred.username}"
                                    }
                                    button {
                                        class: "copy-btn",
                                        style: "background: none; border: none; padding: 2px; color: var(--text-muted); display: inline-flex; align-items: center;",
                                        onclick: {
                                            let user_str = cred.username.clone();
                                            move |_| copier.copy(user_str.clone(), idx, "username")
                                        },
                                        if (copier.copied_field)() == Some((idx, "username")) {
                                            span { style: "color: #34d399;", Check { size: 12 } }
                                        } else {
                                            span { Clipboard { size: 12 } }
                                        }
                                    }
                                }

                                div {
                                    style: "display: flex; align-items: center; gap: 6px; font-family: monospace; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    span {
                                        style: if is_revealed { "color: var(--text); font-weight: 500;" } else { "letter-spacing: 0.1em; opacity: 0.7;" },
                                        "{display_pass}"
                                    }
                                    button {
                                        class: "copy-btn",
                                        style: "background: none; border: none; padding: 2px; color: var(--text-muted); display: inline-flex; align-items: center;",
                                        onclick: {
                                            let pass_str = cred.password.clone();
                                            move |_| copier.copy(pass_str.clone(), idx, "password")
                                        },
                                        if (copier.copied_field)() == Some((idx, "password")) {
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
                                        title: if is_revealed { "Hide Password" } else { "Reveal Password" },
                                        onclick: move |_| {
                                            let mut revs = revealed_passwords.peek().clone();
                                            if revs.contains(&idx) {
                                                revs.remove(&idx);
                                            } else {
                                                revs.insert(idx);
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

#[component]
pub fn CookiesTable(data: ReadOnlySignal<Vec<Cookie>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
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

#[component]
pub fn CardsTable(data: ReadOnlySignal<Vec<CreditCard>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
    let mut copier = use_clipboard();
    let mut revealed_passwords = use_signal(HashSet::<usize>::new);
    
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.name.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 2fr 1fr 2fr 80px; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "Name on Card" }
            span { "Expires" }
            span { "Card Number" }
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
                        LucideCreditCard { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Extracting credit cards..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No credit cards recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, card)| {
                        let idx = *idx;
                        let is_revealed = revealed_passwords().contains(&(idx));
                        let display_number = if is_revealed {
                            card.number.clone()
                        } else {
                            "•••• •••• •••• ••••".to_string()
                        };

                        rsx! {
                            div {
                                key: "card-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 2fr 1fr 2fr 80px; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(card.browser.clone())} }
                                    span { "{card.browser}" }
                                }

                                div {
                                    style: "color: var(--text); font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    "{card.name}"
                                }

                                div {
                                    style: "color: var(--text-muted);",
                                    "{card.month}/{card.year}"
                                }

                                div {
                                    style: "display: flex; align-items: center; gap: 6px; font-family: monospace; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    span {
                                        style: if is_revealed { "color: var(--accent); font-weight: 500;" } else { "letter-spacing: 0.1em; opacity: 0.7;" },
                                        "{display_number}"
                                    }
                                    button {
                                        class: "copy-btn",
                                        style: "background: none; border: none; padding: 2px; color: var(--text-muted); display: inline-flex; align-items: center;",
                                        onclick: {
                                            let val_str = card.number.clone();
                                            move |_| copier.copy(val_str.clone(), idx, "cc_val")
                                        },
                                        if (copier.copied_field)() == Some((idx, "cc_val")) {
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
                                        title: if is_revealed { "Hide Number" } else { "Reveal Number" },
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

#[component]
pub fn AutofillTable(data: ReadOnlySignal<Vec<Autofill>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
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

#[component]
pub fn HistoryTable(data: ReadOnlySignal<Vec<BrowserHistory>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.url.to_lowercase().contains(&q)
            || c.title.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 3fr 2fr 80px; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "URL" }
            span { "Title" }
            span { style: "text-align: right;", "Visits" }
        }

        div {
            style: "flex: 1; overflow-y: auto;",
            if filtered.is_empty() {
                div {
                    style: "display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; gap: 10px; color: var(--text-muted); padding: 3rem;",
                    span {
                        class: if is_loading() { "animate-pulse" } else { "" },
                        style: "color: var(--accent); background: var(--accent-glow); padding: 12px; border-radius: 50%; display: flex; align-items: center; justify-content: center; border: 1px solid var(--border);",
                        Clock { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Extracting browsing history..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No history recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, hist)| {
                        let idx = *idx;

                        rsx! {
                            div {
                                key: "hist-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 3fr 2fr 80px; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(hist.browser.clone())} }
                                    span { "{hist.browser}" }
                                }

                                div {
                                    style: "font-family: monospace; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    a {
                                        href: "{hist.url}",
                                        target: "_blank",
                                        style: "text-decoration: none; color: inherit; hover:underline;",
                                        title: "{hist.url}",
                                        "{hist.url}"
                                    }
                                }

                                div {
                                    style: "color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    title: "{hist.title}",
                                    "{hist.title}"
                                }

                                div {
                                    style: "text-align: right; color: var(--text); font-weight: 500;",
                                    "{hist.visits}"
                                }
                            }
                        }
                    })
                }
            }
        }
    }
}

#[component]
pub fn BookmarksTable(data: ReadOnlySignal<Vec<Bookmark>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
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

#[component]
pub fn DownloadsTable(data: ReadOnlySignal<Vec<Download>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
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

#[component]
pub fn ExtensionsTable(data: ReadOnlySignal<Vec<Extension>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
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

#[component]
pub fn LocalStorageTable(data: ReadOnlySignal<Vec<LocalStorage>>, search_query: ReadOnlySignal<String>, is_loading: ReadOnlySignal<bool>) -> Element {
    let mut copier = use_clipboard();
    let mut revealed_passwords = use_signal(HashSet::<usize>::new);
    
    let filtered = data().into_iter().enumerate().filter(|(_, c)| {
        let q = search_query().to_lowercase();
        c.browser.to_lowercase().contains(&q)
            || c.origin.to_lowercase().contains(&q)
            || c.key.to_lowercase().contains(&q)
    }).collect::<Vec<_>>();

    rsx! {
        div {
            class: "premium-table-header",
            style: "display: grid; grid-template-columns: 120px 2fr 2fr 3fr 100px; padding: 0.75rem 1rem;",
            span { "Browser" }
            span { "Origin / Target" }
            span { "Key" }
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
                        Database { size: 24 }
                    }
                    if is_loading() {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "Scan is active. Extracting local storage and extension databases..." }
                    } else {
                        p { style: "margin: 0; font-size: 0.85rem; font-weight: 500;", "No local storage records recovered yet" }
                    }
                }
            } else {
                {
                    filtered.iter().map(|(idx, ls)| {
                        let idx = *idx;
                        let is_revealed = revealed_passwords().contains(&(idx));
                        let display_value = if is_revealed {
                            ls.value.clone()
                        } else {
                            let v = ls.value.clone();
                            if v.len() > 8 {
                                format!("{}••••••••", &v[0..8])
                            } else {
                                "••••••••".to_string()
                            }
                        };

                        rsx! {
                            div {
                                key: "ls-{idx}",
                                class: "credential-row",
                                style: "display: grid; grid-template-columns: 120px 2fr 2fr 3fr 100px; padding: 0.75rem 1rem; align-items: center; font-size: 0.82rem;",
                                
                                div {
                                    style: "display: flex; align-items: center; gap: 8px; font-weight: 600; color: var(--text);",
                                    span { style: "opacity: 0.8;", {BrowserIcon(ls.browser.clone())} }
                                    span { "{ls.browser}" }
                                }

                                div {
                                    style: "color: var(--text); font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    title: "{ls.origin}",
                                    "{ls.origin}"
                                }

                                div {
                                    style: "font-family: monospace; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    title: "{ls.key}",
                                    "{ls.key}"
                                }

                                div {
                                    style: "display: flex; align-items: center; gap: 6px; font-family: monospace; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding-right: 1rem;",
                                    span {
                                        title: if is_revealed { ls.value.clone() } else { "".to_string() },
                                        style: if is_revealed { "color: var(--text); font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;" } else { "letter-spacing: 0.05em; opacity: 0.7;" },
                                        "{display_value}"
                                    }
                                    button {
                                        class: "copy-btn",
                                        style: "background: none; border: none; padding: 2px; color: var(--text-muted); display: inline-flex; align-items: center; margin-left: auto;",
                                        onclick: {
                                            let val_str = ls.value.clone();
                                            move |_| copier.copy(val_str.clone(), idx, "ls_val")
                                        },
                                        if (copier.copied_field)() == Some((idx, "ls_val")) {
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
