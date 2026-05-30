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
pub fn NetworkCard(
    port: Signal<String>,
    ws_enabled: Signal<bool>,
    ws_port: Signal<String>,
    saving: bool,
    on_save: EventHandler<(String, String)>,
    on_restart: EventHandler<()>,
    on_error: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "max-w-[512px] flex flex-col gap-5",
            
            h3 { class: "text-[11px] font-semibold tracking-widest text-[var(--text-secondary)] uppercase m-0",
                "Network Configuration"
            }
            
            div { class: "flex flex-col gap-4",
                
                // Listener Port
                div { class: "flex flex-col gap-1",
                    label { class: "text-[10px] uppercase tracking-wide block text-[var(--text-secondary)]",
                        "Listener Port"
                    }
                    input {
                        r#type: "number",
                        value: "{port}",
                        oninput: move |e| {
                            let mut port = port;
                            port.set(e.value());
                        },
                        class: "w-full px-2 py-1.5 rounded text-[11px] font-mono bg-[var(--surface-solid)] border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none transition-all focus:border-[var(--accent)] focus:shadow-[0_0_8px_var(--accent-glow)]",
                    }
                }
                
                // WebSocket Switch
                div { class: "flex items-center justify-between py-1",
                    div {
                        div { class: "text-xs font-medium text-[var(--text-primary)]", "WebSocket" }
                        div { class: "text-[10px] text-[var(--text-secondary)]", "Enable WebSocket connections" }
                    }
                    ToggleSwitch {
                        checked: ws_enabled(),
                        on_change: move |v| {
                            let mut ws_enabled = ws_enabled;
                            ws_enabled.set(v);
                            on_save.call(("ws_enabled".into(), v.to_string()));
                        }
                    }
                }
                
                // WebSocket Port
                div { class: "flex flex-col gap-1",
                    label { class: "text-[10px] uppercase tracking-wide block text-[var(--text-secondary)]",
                        "WebSocket Port"
                    }
                    input {
                        r#type: "number",
                        value: "{ws_port}",
                        oninput: move |e| {
                            let mut ws_port = ws_port;
                            ws_port.set(e.value());
                        },
                        class: "w-full px-2 py-1.5 rounded text-[11px] font-mono bg-[var(--surface-solid)] border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none transition-all focus:border-[var(--accent)] focus:shadow-[0_0_8px_var(--accent-glow)]",
                    }
                }
                
                // Save button
                button {
                    onclick: move |_| {
                        let port_val = port();
                        let ws_port_val = ws_port();
                        
                        if let Ok(p) = port_val.parse::<u16>() {
                            if p > 0 {
                                on_save.call(("quic_port".into(), port_val));
                                if let Ok(wsp) = ws_port_val.parse::<u16>() {
                                    if wsp > 0 {
                                        on_save.call(("ws_port".into(), ws_port_val));
                                    }
                                }
                                on_restart.call(());
                            } else {
                                on_error.call("Invalid listener port".into());
                            }
                        } else {
                            on_error.call("Invalid port number".into());
                        }
                    },
                    disabled: saving,
                    class: "w-full px-3 py-1.5 rounded text-[11px] font-semibold cursor-pointer transition-all bg-[var(--accent)] text-white border border-white/15 outline-none hover:shadow-[0_0_10px_var(--accent-glow)] disabled:opacity-50 disabled:cursor-not-allowed mt-2",
                    if saving { "Saving..." } else { "Save & Restart Listener" }
                }
            }
        }
    }
}
