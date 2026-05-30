use dioxus::prelude::*;

#[component]
fn ToggleSwitch(checked: bool, on_change: EventHandler<bool>) -> Element {
    let bg = if checked { "bg-[var(--accent)]" } else { "bg-white/10" };
    let border = if checked { "border-white/20" } else { "border-white/5" };
    let shadow = if checked { "shadow-[0_0_15px_var(--accent-glow)]" } else { "shadow-none" };
    let left = if checked { "left-[18px]" } else { "left-[2px]" };

    rsx! {
        button {
            onclick: move |_| on_change.call(!checked),
            class: "relative w-[34px] h-[18px] rounded-full {bg} border {border} {shadow} cursor-pointer transition-all duration-300 flex-shrink-0 outline-none p-0 m-0",
            div {
                class: "absolute top-[1px] {left} w-[14px] h-[14px] bg-white rounded-full transition-all duration-300 shadow-[0_2px_4px_rgba(0,0,0,0.35)]"
            }
        }
    }
}

#[component]
pub fn SecurityCard(
    two_factor: Signal<bool>,
    notifications: Signal<bool>,
    session_timeout: Signal<String>,
    on_save: EventHandler<(String, String)>,
) -> Element {
    rsx! {
        div { class: "max-w-[512px] flex flex-col gap-5",
            
            h3 { class: "text-[11px] font-semibold tracking-widest text-[var(--text-secondary)] uppercase m-0",
                "Security Settings"
            }
            
            div { class: "flex flex-col gap-3",
                
                // Two-Factor
                div { class: "flex items-center justify-between py-2",
                    div {
                        div { class: "text-xs font-medium text-[var(--text-primary)]", "Two-Factor Authentication" }
                        div { class: "text-[10px] text-[var(--text-secondary)]", "Require 2FA for login" }
                    }
                    ToggleSwitch {
                        checked: two_factor(),
                        on_change: move |v| {
                            let mut two_factor = two_factor;
                            two_factor.set(v);
                            on_save.call(("two_factor".into(), v.to_string()));
                        }
                    }
                }
                
                div { class: "h-[1px] bg-[var(--border-subtle)] w-full" }
                
                // Notifications
                div { class: "flex items-center justify-between py-2",
                    div {
                        div { class: "text-xs font-medium text-[var(--text-primary)]", "Notifications" }
                        div { class: "text-[10px] text-[var(--text-secondary)]", "Alert on security events" }
                    }
                    ToggleSwitch {
                        checked: notifications(),
                        on_change: move |v| {
                            let mut notifications = notifications;
                            notifications.set(v);
                            on_save.call(("notifications".into(), v.to_string()));
                        }
                    }
                }
                
                div { class: "h-[1px] bg-[var(--border-subtle)] w-full" }
                
                // Session Timeout
                div { class: "flex flex-col gap-1 py-2",
                    label { class: "text-[10px] uppercase tracking-wide block text-[var(--text-secondary)]",
                        "Session Timeout (minutes)"
                    }
                    input {
                        r#type: "number",
                        value: "{session_timeout}",
                        oninput: move |e| {
                            let mut session_timeout = session_timeout;
                            session_timeout.set(e.value());
                        },
                        onchange: move |e| {
                            on_save.call(("session_timeout".into(), e.value()));
                        },
                        class: "w-full px-2 py-1.5 rounded text-[11px] font-mono bg-[var(--surface-solid)] border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none transition-all focus:border-[var(--accent)] focus:shadow-[0_0_8px_var(--accent-glow)]",
                    }
                }
            }
        }
    }
}
