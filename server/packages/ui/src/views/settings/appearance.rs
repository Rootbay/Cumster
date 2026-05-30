use dioxus::prelude::*;
use lucide_dioxus::Palette;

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
pub fn AppearanceCard(
    theme: Signal<String>,
    animations: Signal<bool>,
    compact_mode: Signal<bool>,
    on_save: EventHandler<(String, String)>,
) -> Element {
    let current_theme = theme();
    
    rsx! {
        div { class: "max-w-[512px] flex flex-col gap-5",
            
            h3 { class: "text-[11px] font-semibold tracking-widest text-[var(--text-secondary)] uppercase m-0",
                "Appearance"
            }
            
            div { class: "flex flex-col gap-3",
                
                // Theme row
                div { class: "flex items-center justify-between py-2",
                    div {
                        div { class: "text-xs font-medium text-[var(--text-primary)]", "Theme" }
                        div { class: "text-[10px] text-[var(--text-secondary)]", "Select application theme" }
                    }
                    div { class: "flex gap-1",
                        for t in ["midnight", "cyber", "crimson", "slate"] {
                            {
                                let is_selected = current_theme == t;
                                let bg = if is_selected { "bg-[var(--accent-dim)]" } else { "bg-transparent" };
                                let color = if is_selected { "text-[var(--accent)]" } else { "text-[var(--text-secondary)]" };
                                let border_color = if is_selected { "border-[var(--accent)]" } else { "border-[var(--border-subtle)]" };
                                let on_save = on_save;
                                
                                rsx! {
                                    button {
                                        key: "{t}",
                                        onclick: move |_| {
                                            let mut theme = theme;
                                            theme.set(t.to_string());
                                            on_save.call(("theme".into(), t.to_string()));
                                        },
                                        class: "px-3 py-1 rounded text-[10px] font-medium capitalize transition-all duration-200 cursor-pointer {bg} {color} border {border_color} outline-none",
                                        "{t}"
                                    }
                                }
                            }
                        }
                    }
                }
                
                div { class: "h-[1px] bg-[var(--border-subtle)] w-full" }
                
                // Animations row
                div { class: "flex items-center justify-between py-2",
                    div {
                        div { class: "text-xs font-medium text-[var(--text-primary)]", "Animations" }
                        div { class: "text-[10px] text-[var(--text-secondary)]", "Enable UI animations" }
                    }
                    ToggleSwitch {
                        checked: animations(),
                        on_change: move |v| {
                            let mut animations = animations;
                            animations.set(v);
                            on_save.call(("animations".into(), v.to_string()));
                        }
                    }
                }
                
                div { class: "h-[1px] bg-[var(--border-subtle)] w-full" }
                
                // Compact Mode row
                div { class: "flex items-center justify-between py-2",
                    div {
                        div { class: "text-xs font-medium text-[var(--text-primary)]", "Compact Mode" }
                        div { class: "text-[10px] text-[var(--text-secondary)]", "Reduce spacing for more content" }
                    }
                    ToggleSwitch {
                        checked: compact_mode(),
                        on_change: move |v| {
                            let mut compact_mode = compact_mode;
                            compact_mode.set(v);
                            on_save.call(("compact_mode".into(), v.to_string()));
                        }
                    }
                }
            }
        }
    }
}
