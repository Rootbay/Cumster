use dioxus::prelude::*;
use lucide_dioxus::{
    Monitor, Play, Info, Speaker, Globe
};
use shared::models::trolling::*;
use crate::auth_state::AuthState;

#[component]
pub fn TrollingTab(
    hwid: String,
    overlay_active: Signal<bool>,
    overlay_type: Signal<String>,
    overlay_duration: Signal<i32>,
    overlay_time_left: Signal<i32>,
    screen_rotation: Signal<i32>,
    selected_loop: Signal<String>,
    loop_active: Signal<bool>,
    taskbar_hidden: Signal<bool>,
    desktop_hidden: Signal<bool>,
    input_locked: Signal<bool>,
    on_toggle_overlay: EventHandler<()>,
) -> Element {
    let auth = use_context::<AuthState>();
    let mut tts_text = use_signal(|| "".to_string());
    let mut jumpscare_url = use_signal(|| "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string());
    let left = overlay_time_left();
    let min = left / 60;
    let sec = left % 60;
    let time_string = format!("Active ({:02}:{:02}) 🔴", min, sec);

    let dispatch_trolling = {
        let hwid = hwid.clone();
        let auth = auth.clone();
        move |endpoint: &'static str, payload: serde_json::Value| {
            let hwid = hwid.clone();
            let auth = auth.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(c) = auth.api_client() {
                    let _ = c.post(format!("{}/api/clients/{}/trolling/{}", api_url, hwid, endpoint))
                        .json(&payload)
                        .send()
                        .await;
                }
            });
        }
    };

    rsx! {
        h3 { class: "m-0 mb-4 text-lg font-semibold text-[var(--text-primary)] border-b border-[var(--border-subtle)] pb-2",
            "Trolling & Mischief Tools"
        }
        
        div { class: "flex flex-col gap-3",
            
            // Row 1: System Overlay Manager
            div { class: "flex flex-col gap-3 p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center justify-between",
                    div { class: "flex items-center gap-2.5",
                        Monitor { size: 18, class: "text-[var(--accent)]" }
                        span { class: "text-sm font-medium text-[var(--text-primary)]", "System Overlay Lock" }
                        span { 
                            class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                            title: "Lock target monitors with a selected overlay type for a predefined duration.",
                            Info { size: 14 }
                        }
                    }
                    if overlay_active() {
                        span { 
                            class: "text-[11px] px-2 py-0.5 rounded-full font-semibold bg-red-500/15 text-red-400 inline-flex items-center gap-1",
                            if overlay_duration() == 0 {
                                "Active (Indefinite) 🔴"
                            } else {
                                "{time_string}"
                            }
                        }
                    }
                }
                div { class: "flex items-center justify-end gap-2 w-full",
                    select {
                        class: "w-[140px] bg-[rgba(0,0,0,0.2)] border border-[var(--border-subtle)] focus:border-[var(--accent)] rounded px-2 py-1 text-xs text-[var(--text-primary)] outline-none transition-colors",
                        value: "{overlay_type}",
                        disabled: overlay_active(),
                        onchange: move |e| overlay_type.set(e.value()),
                        option { value: "black", "Black Screen" }
                        option { value: "updates", "Fake Win Updates" }
                        option { value: "bsod", "Fake BSOD" }
                    }
                    select {
                        class: "w-[110px] bg-[rgba(0,0,0,0.2)] border border-[var(--border-subtle)] focus:border-[var(--accent)] rounded px-2 py-1 text-xs text-[var(--text-primary)] outline-none transition-colors",
                        value: "{overlay_duration}",
                        disabled: overlay_active(),
                        onchange: move |e| {
                            if let Ok(val) = e.value().parse::<i32>() {
                                overlay_duration.set(val);
                            }
                        },
                        option { value: "0", "Indefinite" }
                        option { value: "10", "10 seconds" }
                        option { value: "30", "30 seconds" }
                        option { value: "60", "1 minute" }
                        option { value: "300", "5 minutes" }
                        option { value: "600", "10 minutes" }
                        option { value: "1800", "30 minutes" }
                    }
                    button {
                        class: format!("px-3 py-1 text-xs font-semibold rounded transition-colors border cursor-pointer {}",
                            if overlay_active() { "bg-red-500/10 text-red-400 border-red-500/20 hover:bg-red-500/20" } else { "bg-[var(--accent)]/10 text-[var(--accent)] border-[var(--accent)]/30 hover:bg-[var(--accent)] hover:text-white hover:border-transparent" }
                        ),
                        onclick: move |_| {
                            on_toggle_overlay.call(());
                        },
                        if overlay_active() { "Stop Overlay" } else { "Start Overlay" }
                    }
                }
            }
            
            // Row 2: Screen Orientation
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    Monitor { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Screen Orientation" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Rotate the target monitors display angle remotely.",
                        Info { size: 14 }
                    }
                }
                div { class: "flex gap-1 bg-black/20 p-1 rounded-md",
                    for rot in [0, 90, 180, 270] {
                        button {
                            class: format!("px-2 py-1 rounded text-xs font-semibold transition-colors border-none cursor-pointer {}", if screen_rotation() == rot { "bg-[var(--accent)] text-white" } else { "bg-transparent text-[var(--text-secondary)] hover:text-white" }),
                            onclick: {
                                let dt = dispatch_trolling.clone();
                                move |_| {
                                    screen_rotation.set(rot);
                                    let req = RotationRequest { rotation: rot };
                                    dt("rotation", serde_json::to_value(req).unwrap());
                                }
                            },
                            "{rot}°"
                        }
                    }
                }
            }
            
            // Row 3: Taskbar Toggle
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    Monitor { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Hide System Taskbar" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Remotely hide or show the target operating system taskbar instantly.",
                        Info { size: 14 }
                    }
                }
                label {
                    class: "switch-container",
                    input {
                        r#type: "checkbox",
                        class: "switch-input",
                        checked: taskbar_hidden(),
                        onchange: {
                            let dt = dispatch_trolling.clone();
                            move |_| {
                                let next_val = !taskbar_hidden();
                                taskbar_hidden.set(next_val);
                                let req = TaskbarRequest { hidden: next_val };
                                dt("taskbar", serde_json::to_value(req).unwrap());
                            }
                        }
                    }
                    span { class: "switch-track", span { class: "switch-thumb" } }
                }
            }

            // Row 4: Desktop Toggle
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    Monitor { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Hide Desktop Icons" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Remotely hide or restore all shortcut icons on the target desktop.",
                        Info { size: 14 }
                    }
                }
                label {
                    class: "switch-container",
                    input {
                        r#type: "checkbox",
                        class: "switch-input",
                        checked: desktop_hidden(),
                        onchange: {
                            let dt = dispatch_trolling.clone();
                            move |_| {
                                let next_val = !desktop_hidden();
                                desktop_hidden.set(next_val);
                                let req = DesktopRequest { hidden: next_val };
                                dt("desktop", serde_json::to_value(req).unwrap());
                            }
                        }
                    }
                    span { class: "switch-track", span { class: "switch-thumb" } }
                }
            }

            // Row 5: Input Lock
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    Monitor { size: 18, class: "text-[var(--accent)]" }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Physical Input Lock" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Disable or enable physical keyboard and mouse input events on the target client computer.",
                        Info { size: 14 }
                    }
                }
                label {
                    class: "switch-container",
                    input {
                        r#type: "checkbox",
                        class: "switch-input",
                        checked: input_locked(),
                        onchange: {
                            let dt = dispatch_trolling.clone();
                            move |_| {
                                let next_val = !input_locked();
                                input_locked.set(next_val);
                                let req = InputLockRequest { locked: next_val };
                                dt("input", serde_json::to_value(req).unwrap());
                            }
                        }
                    }
                    span { class: "switch-track", span { class: "switch-thumb" } }
                }
            }
            
            // Row 6: Infinite Loops
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-2.5",
                    if loop_active() {
                        span {
                            class: "w-1.5 h-1.5 rounded-full bg-[var(--accent)] self-center mx-[3px] animate-pulse shadow-[0_0_8px_var(--accent)]"
                        }
                    } else {
                        Play { size: 18, class: "text-[var(--accent)]" }
                    }
                    span { class: "text-sm font-medium text-[var(--text-primary)]", "Infinite Loops Preset" }
                    span { 
                        class: "text-[var(--text-secondary)] cursor-help hover:text-[var(--text-primary)] transition-colors",
                        title: "Trigger continuous client tasks like alert spammers or mouse locks natively.",
                        Info { size: 14 }
                    }
                    select {
                        class: "ml-2 w-[140px] bg-[rgba(0,0,0,0.2)] border border-[var(--border-subtle)] focus:border-[var(--accent)] rounded px-2 py-1 text-xs text-[var(--text-primary)] outline-none transition-colors",
                        value: "{selected_loop}",
                        onchange: move |e| selected_loop.set(e.value()),
                        option { value: "beep", "Infinite Beeps" }
                        option { value: "msgbox", "MessageBox Spam" }
                        option { value: "crazy_mouse", "Crazy Mouse (Chaos)" }
                        option { value: "cdopen", "Optical Drive Spam" }
                    }
                }
                button {
                    class: format!("px-3 py-1.5 text-xs font-semibold rounded transition-colors border cursor-pointer {}",
                        if loop_active() { "bg-red-500/10 text-red-400 border-red-500/20 hover:bg-red-500/20" } else { "bg-[var(--accent)]/10 text-[var(--accent)] border-[var(--accent)]/30 hover:bg-[var(--accent)] hover:text-white hover:border-transparent" }
                    ),
                    onclick: {
                        let dt = dispatch_trolling.clone();
                        move |_| {
                            let next_val = !loop_active();
                            loop_active.set(next_val);
                            let req = LoopRequest { active: next_val, loop_type: selected_loop() };
                            dt("loop", serde_json::to_value(req).unwrap());
                        }
                    },
                    if loop_active() { "Terminate" } else { "Trigger Loop" }
                }
            }
            // Text-to-Speech (TTS)
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-3",
                    Speaker { size: 16, class: "text-[var(--text-secondary)]" }
                    div { class: "flex flex-col",
                        span { class: "text-xs font-semibold text-[var(--text-primary)]", "Text to Speech" }
                        span { class: "text-[10px] text-[var(--text-secondary)]", "Make the client's computer speak out loud" }
                    }
                }
                div { class: "flex items-center gap-2",
                    input {
                        id: "tts-input",
                        class: "w-[180px] bg-[rgba(0,0,0,0.2)] border border-[var(--border-subtle)] focus:border-[var(--accent)] rounded px-2 py-1.5 text-xs text-[var(--text-primary)] outline-none transition-colors",
                        placeholder: "I am watching you...",
                        value: "{tts_text}",
                        oninput: move |e| tts_text.set(e.value()),
                    }
                    button {
                        class: "px-3 py-1.5 text-xs font-semibold rounded transition-colors border cursor-pointer bg-[var(--accent)]/10 hover:bg-[var(--accent)] hover:text-white text-[var(--accent)] border-[var(--accent)]/30 hover:border-transparent",
                        onclick: {
                            let hwid = hwid.clone();
                            let auth = auth.clone();
                            move |_| {
                                let hwid = hwid.clone();
                                let auth = auth.clone();
                                let text = tts_text().trim().to_string();
                                if text.is_empty() { return; }
                                spawn(async move {
                                    let api_url = AuthState::api_url();
                                    if let Some(c) = auth.api_client() {
                                        let req = shared::models::trolling::TtsRequest {
                                            text,
                                        };
                                        let _ = c.post(format!("{}/api/clients/{}/trolling/tts", api_url, hwid))
                                            .json(&req)
                                            .send()
                                            .await;
                                    }
                                });
                            }
                        },
                        "Speak"
                    }
                }
            }

            // URL Jumpscare
            div { class: "flex items-center justify-between p-4 bg-[var(--surface-glass)] border border-[var(--border-subtle)] rounded",
                div { class: "flex items-center gap-3",
                    Globe { size: 16, class: "text-[var(--text-secondary)]" }
                    div { class: "flex flex-col",
                        span { class: "text-xs font-semibold text-[var(--text-primary)]", "URL Jumpscare" }
                        span { class: "text-[10px] text-[var(--text-secondary)]", "Force open a website instantly" }
                    }
                }
                div { class: "flex items-center gap-2",
                    input {
                        id: "url-input",
                        class: "w-[180px] bg-[rgba(0,0,0,0.2)] border border-[var(--border-subtle)] focus:border-[var(--accent)] rounded px-2 py-1.5 text-xs text-[var(--text-primary)] outline-none transition-colors",
                        placeholder: "https://...",
                        value: "{jumpscare_url}",
                        oninput: move |e| jumpscare_url.set(e.value()),
                    }
                    button {
                        class: "px-3 py-1.5 text-xs font-semibold rounded transition-colors border cursor-pointer bg-red-500/10 hover:bg-red-500 hover:text-white text-red-400 border-red-500/20 hover:border-transparent",
                        onclick: {
                            let hwid = hwid.clone();
                            let auth = auth.clone();
                            move |_| {
                                let hwid = hwid.clone();
                                let auth = auth.clone();
                                let url = jumpscare_url().trim().to_string();
                                if url.is_empty() { return; }
                                spawn(async move {
                                    let api_url = AuthState::api_url();
                                    if let Some(c) = auth.api_client() {
                                        let req = shared::models::misc::OpenUrlRequest {
                                            url,
                                            browser: "default".to_string(),
                                            jumpscare: true,
                                        };
                                        let _ = c.post(format!("{}/api/clients/{}/openurl", api_url, hwid))
                                            .json(&req)
                                            .send()
                                            .await;
                                    }
                                });
                            }
                        },
                        "Launch"
                    }
                }
            }
        }
    }
}
