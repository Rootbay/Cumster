use crate::auth_state::AuthState;
use dioxus::prelude::*;
use lucide_dioxus::{Globe, ExternalLink, Play, Sparkles};

// Custom Lucide-matching inline SVGs for Browser Logos
#[allow(non_snake_case)]
fn ChromeIcon() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "20",
            height: "20",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "12", cy: "12", r: "10" }
            circle { cx: "12", cy: "12", r: "4" }
            line { x1: "21.17", y1: "8", x2: "12", y2: "8" }
            line { x1: "3.95", y1: "6.06", x2: "8.54", y2: "14" }
            line { x1: "10.88", y1: "21.94", x2: "15.46", y2: "14" }
        }
    }
}

#[allow(non_snake_case)]
fn EdgeIcon() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "20",
            height: "20",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M2 12C2 6.47715 6.47715 2 12 2C17.5228 2 22 6.47715 22 12C22 17.5228 17.5228 22 12 22" }
            path { d: "M12 2C6 2 4 8 4 12C4 16 7 20 12 20C17 20 20 15 20 12C20 9 16 6 12 6C8 6 6.5 9 6.5 12C6.5 15 9 16 12 16C15 16 16.5 14.5 16.5 13" }
        }
    }
}

#[allow(non_snake_case)]
fn FirefoxIcon() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "20",
            height: "20",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 3.5 2.5 6 .5-1.5 1-2.5 1.5-2.5A6 6 0 0 1 21 15.5a7 7 0 0 1-14 0c0-1.5.5-3 1.5-1" }
            circle { cx: "12", cy: "15", r: "3" }
        }
    }
}

#[allow(non_snake_case)]
fn BraveIcon() -> Element {
    rsx! {
        svg {
            view_box: "0 0 24 24",
            width: "20",
            height: "20",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M12 2L16.5 6L21 4.5L19.5 10.5L21.5 16.5L16.5 18L12 22L7.5 18L2.5 16.5L4.5 10.5L3 4.5L7.5 6L12 2Z" }
            path { d: "M12 11V14" }
            path { d: "M9 10L10 11" }
            path { d: "M15 10L14 11" }
            path { d: "M8.5 15.5H15.5" }
        }
    }
}

#[component]
pub fn OpenUrl(hwid: String) -> Element {
    let auth = use_context::<AuthState>();
    let mut url = use_signal(|| "".to_string());
    let mut selected_browser = use_signal(|| "default".to_string());
    let mut status_message = use_signal(|| None::<String>);
    let mut is_loading = use_signal(|| false);
    let mut is_success = use_signal(|| None::<bool>);

    let presets = vec![
        ("Rickroll", "https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
        ("Google", "https://www.google.com"),
        ("YouTube", "https://www.youtube.com"),
        ("GitHub", "https://github.com"),
    ];

    let handle_dispatch = {
        let hwid = hwid.clone();
        move |_| {
            let hwid = hwid.clone();
            let target_url = url().trim().to_string();
            let browser = selected_browser().clone();

            if target_url.is_empty() {
                status_message.set(Some("Please enter a valid URL".to_string()));
                is_success.set(Some(false));
                return;
            }

            is_loading.set(true);
            status_message.set(None);
            is_success.set(None);

            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let req = shared::models::misc::OpenUrlRequest {
                        url: target_url,
                        browser,
                        jumpscare: false,
                    };

                    match client
                        .post(format!("{}/api/clients/{}/openurl", api_url, hwid))
                        .json(&req)
                        .send()
                        .await
                    {
                        Ok(resp) => {
                            if resp.status().is_success() {
                                if let Ok(val) = resp.json::<serde_json::Value>().await {
                                    let msg = val.get("message")
                                        .and_then(|m| m.as_str())
                                        .unwrap_or("URL command dispatched")
                                        .to_string();
                                    status_message.set(Some(msg));
                                    is_success.set(Some(true));
                                } else {
                                    status_message.set(Some("Command sent successfully".to_string()));
                                    is_success.set(Some(true));
                                }
                            } else {
                                status_message.set(Some(format!("Error: HTTP {}", resp.status())));
                                is_success.set(Some(false));
                            }
                        }
                        Err(e) => {
                            status_message.set(Some(format!("Connection failure: {}", e)));
                            is_success.set(Some(false));
                        }
                    }
                } else {
                    status_message.set(Some("Operator authentication required".to_string()));
                    is_success.set(Some(false));
                }
                is_loading.set(false);
            });
        }
    };

    rsx! {
        div {
            style: "display: flex; flex-direction: column; width: 100%; height: 100%; background: var(--bg); color: var(--text); font-family: 'Inter', sans-serif; padding: 1.5rem; gap: 1.25rem; overflow-y: auto; box-sizing: border-box;",

            // Header Section
            div {
                style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid var(--border); padding-bottom: 0.75rem;",
                div {
                    style: "display: flex; align-items: center; gap: 10px;",
                    span {
                        style: "color: var(--accent); display: flex; align-items: center; justify-content: center; background: var(--accent-glow); padding: 8px; border-radius: 10px; border: 1px solid var(--border);",
                        Globe { size: 20 }
                    }
                    div {
                        h2 { style: "margin: 0; font-size: 1.15rem; font-weight: 600; color: var(--text); letter-spacing: -0.01em;",
                            "Remote URL Dispatcher"
                        }
                        p { style: "margin: 0; font-size: 0.75rem; color: var(--text-muted);",
                            "Launch web pages directly on the client machine"
                        }
                    }
                }
                div {
                    style: "background: rgba(16, 185, 129, 0.08); border: 1px solid rgba(16, 185, 129, 0.15); color: #34d399; padding: 4px 10px; border-radius: 9999px; font-size: 0.7rem; font-weight: 600; display: flex; align-items: center; gap: 6px;",
                    span { style: "width: 5px; height: 5px; background: #10b981; border-radius: 50%; display: inline-block; box-shadow: 0 0 6px #10b981;" }
                    "Online"
                }
            }

            // Input field
            div {
                style: "display: flex; flex-direction: column; gap: 6px;",
                label { style: "font-size: 0.75rem; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em;",
                    "Target URL"
                }
                div {
                    style: "position: relative; display: flex; align-items: center;",
                    input {
                        class: "premium-input premium-input-mono",
                        style: "width: 100%; padding: 0.55rem 0.75rem 0.55rem 2.25rem; font-size: 0.82rem; outline: none; border-radius: 8px;",
                        placeholder: "https://example.com",
                        value: "{url}",
                        oninput: move |e| url.set(e.value().clone()),
                    }
                    span {
                        style: "position: absolute; left: 0.75rem; color: var(--text-muted); display: flex; align-items: center; opacity: 0.7;",
                        ExternalLink { size: 14 }
                    }
                }
            }

            // Browser Selector Cards Grid
            div {
                style: "display: flex; flex-direction: column; gap: 6px;",
                label { style: "font-size: 0.75rem; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em;",
                    "Select Target Browser"
                }
                div {
                    style: "display: grid; grid-template-columns: repeat(5, 1fr); gap: 8px;",
                    
                    // Card: System Default
                    {
                        let id = "default";
                        let is_selected = selected_browser() == id;
                        let border_style = if is_selected { "1px solid var(--accent)" } else { "1px solid var(--border)" };
                        let bg_style = if is_selected { "var(--accent-glow)" } else { "var(--input-bg)" };
                        let shadow_style = if is_selected { "0 0 8px var(--accent-glow)" } else { "none" };
                        let icon_color = if is_selected { "var(--accent)" } else { "var(--text-muted)" };
                        rsx! {
                            div {
                                style: "display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 0.6rem; border-radius: 8px; cursor: pointer; transition: all 0.2s; text-align: center; gap: 4px; border: {border_style}; background: {bg_style}; box-shadow: {shadow_style};",
                                onclick: move |_| selected_browser.set(id.to_string()),
                                span { style: "color: {icon_color}; height: 20px; display: flex; align-items: center;", Globe { size: 18 } }
                                span { style: "font-size: 0.7rem; font-weight: 600; color: if is_selected { \"var(--text)\" } else { \"var(--text-muted)\" }; white-space: nowrap;", "Default" }
                            }
                        }
                    }

                    // Card: Google Chrome
                    {
                        let id = "chrome";
                        let is_selected = selected_browser() == id;
                        let border_style = if is_selected { "1px solid var(--accent)" } else { "1px solid var(--border)" };
                        let bg_style = if is_selected { "var(--accent-glow)" } else { "var(--input-bg)" };
                        let shadow_style = if is_selected { "0 0 8px var(--accent-glow)" } else { "none" };
                        let icon_color = if is_selected { "var(--accent)" } else { "var(--text-muted)" };
                        rsx! {
                            div {
                                style: "display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 0.6rem; border-radius: 8px; cursor: pointer; transition: all 0.2s; text-align: center; gap: 4px; border: {border_style}; background: {bg_style}; box-shadow: {shadow_style};",
                                onclick: move |_| selected_browser.set(id.to_string()),
                                span { style: "color: {icon_color}; height: 20px; display: flex; align-items: center;", ChromeIcon {} }
                                span { style: "font-size: 0.7rem; font-weight: 600; color: if is_selected { \"var(--text)\" } else { \"var(--text-muted)\" }; white-space: nowrap;", "Chrome" }
                            }
                        }
                    }

                    // Card: Microsoft Edge
                    {
                        let id = "edge";
                        let is_selected = selected_browser() == id;
                        let border_style = if is_selected { "1px solid var(--accent)" } else { "1px solid var(--border)" };
                        let bg_style = if is_selected { "var(--accent-glow)" } else { "var(--input-bg)" };
                        let shadow_style = if is_selected { "0 0 8px var(--accent-glow)" } else { "none" };
                        let icon_color = if is_selected { "var(--accent)" } else { "var(--text-muted)" };
                        rsx! {
                            div {
                                style: "display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 0.6rem; border-radius: 8px; cursor: pointer; transition: all 0.2s; text-align: center; gap: 4px; border: {border_style}; background: {bg_style}; box-shadow: {shadow_style};",
                                onclick: move |_| selected_browser.set(id.to_string()),
                                span { style: "color: {icon_color}; height: 20px; display: flex; align-items: center;", EdgeIcon {} }
                                span { style: "font-size: 0.7rem; font-weight: 600; color: if is_selected { \"var(--text)\" } else { \"var(--text-muted)\" }; white-space: nowrap;", "Edge" }
                            }
                        }
                    }

                    // Card: Mozilla Firefox
                    {
                        let id = "firefox";
                        let is_selected = selected_browser() == id;
                        let border_style = if is_selected { "1px solid var(--accent)" } else { "1px solid var(--border)" };
                        let bg_style = if is_selected { "var(--accent-glow)" } else { "var(--input-bg)" };
                        let shadow_style = if is_selected { "0 0 8px var(--accent-glow)" } else { "none" };
                        let icon_color = if is_selected { "var(--accent)" } else { "var(--text-muted)" };
                        rsx! {
                            div {
                                style: "display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 0.6rem; border-radius: 8px; cursor: pointer; transition: all 0.2s; text-align: center; gap: 4px; border: {border_style}; background: {bg_style}; box-shadow: {shadow_style};",
                                onclick: move |_| selected_browser.set(id.to_string()),
                                span { style: "color: {icon_color}; height: 20px; display: flex; align-items: center;", FirefoxIcon {} }
                                span { style: "font-size: 0.7rem; font-weight: 600; color: if is_selected { \"var(--text)\" } else { \"var(--text-muted)\" }; white-space: nowrap;", "Firefox" }
                            }
                        }
                    }

                    // Card: Brave Browser
                    {
                        let id = "brave";
                        let is_selected = selected_browser() == id;
                        let border_style = if is_selected { "1px solid var(--accent)" } else { "1px solid var(--border)" };
                        let bg_style = if is_selected { "var(--accent-glow)" } else { "var(--input-bg)" };
                        let shadow_style = if is_selected { "0 0 8px var(--accent-glow)" } else { "none" };
                        let icon_color = if is_selected { "var(--accent)" } else { "var(--text-muted)" };
                        rsx! {
                            div {
                                style: "display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 0.6rem; border-radius: 8px; cursor: pointer; transition: all 0.2s; text-align: center; gap: 4px; border: {border_style}; background: {bg_style}; box-shadow: {shadow_style};",
                                onclick: move |_| selected_browser.set(id.to_string()),
                                span { style: "color: {icon_color}; height: 20px; display: flex; align-items: center;", BraveIcon {} }
                                span { style: "font-size: 0.7rem; font-weight: 600; color: if is_selected { \"var(--text)\" } else { \"var(--text-muted)\" }; white-space: nowrap;", "Brave" }
                            }
                        }
                    }
                }
            }

            // Presets Bar
            div {
                style: "display: flex; flex-direction: column; gap: 6px;",
                label { style: "font-size: 0.75rem; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em;",
                    "Troll & Utility Presets"
                }
                div {
                    style: "display: flex; flex-wrap: wrap; gap: 8px;",
                    for (name, val) in presets.clone() {
                        {
                            let is_rick = name == "Rickroll";
                            let bg_btn = if is_rick {
                                "rgba(239, 68, 68, 0.08)"
                            } else {
                                "var(--input-bg)"
                            };
                            let border_btn = if is_rick {
                                "1px solid rgba(239, 68, 68, 0.25)"
                            } else {
                                "1px solid var(--border)"
                            };
                            let text_color = if is_rick {
                                "#fca5a5"
                            } else {
                                "var(--text-muted)"
                            };
                            
                            rsx! {
                                button {
                                    style: "padding: 5px 12px; border-radius: 6px; font-size: 0.75rem; font-weight: 500; cursor: pointer; transition: all 0.15s; background: {bg_btn}; border: {border_btn}; color: {text_color}; display: flex; align-items: center; gap: 4px; outline: none;",
                                    onclick: move |_| url.set(val.to_string()),
                                    if is_rick {
                                        span { style: "display: flex; align-items: center; color: #f87171;", Sparkles { size: 10 } }
                                    }
                                    "{name}"
                                }
                            }
                        }
                    }
                }
            }

            // Action / Status Block (No Dispatch Preview, highly compact)
            div {
                style: "display: flex; flex-direction: column; gap: 10px; margin-top: auto; padding-top: 0.5rem;",

                // Status Alert Block
                if let Some(msg) = status_message() {
                    {
                        let success = is_success().unwrap_or(false);
                        let bg_box = if success { "rgba(16, 185, 129, 0.08)" } else { "rgba(239, 68, 68, 0.08)" };
                        let border_box = if success { "1px solid rgba(16, 185, 129, 0.2)" } else { "1px solid rgba(239, 68, 68, 0.2)" };
                        let text_box = if success { "#34d399" } else { "#fca7a7" };
                        
                        rsx! {
                            div {
                                style: "padding: 8px 12px; border-radius: 8px; font-size: 0.75rem; font-weight: 500; display: flex; flex-direction: column; gap: 2px; background: {bg_box}; border: {border_box}; color: {text_box};",
                                span { style: "font-weight: bold; text-transform: uppercase; font-size: 0.6rem; opacity: 0.8;",
                                    if success { "Dispatched successfully" } else { "Error" }
                                }
                                span { "{msg}" }
                            }
                        }
                    }
                }

                // Launch button (adapted to themes.css .btn-premium-primary style)
                button {
                    class: "btn-premium-primary",
                    style: "width: 100%; display: flex; align-items: center; justify-content: center; gap: 6px;",
                    disabled: is_loading(),
                    onclick: handle_dispatch,
                    if is_loading() {
                        "Launching..."
                    } else {
                        Play { size: 14 }
                        "Launch URL on Client"
                    }
                }
            }
        }
    }
}
