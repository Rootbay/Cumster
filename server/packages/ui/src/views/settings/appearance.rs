use dioxus::prelude::*;
use lucide_dioxus::Palette;

#[component]
pub fn AppearanceCard(
    theme: Signal<String>,
    animations: Signal<bool>,
    on_save: EventHandler<(String, String)>,
) -> Element {
    let current_theme = theme();
    rsx! {
        div { class: "settings-card",
            div { class: "settings-card-header",
                Palette { color: "currentColor", size: 20 }
                h3 { class: "settings-card-title", "Appearance" }
            }

            // Theme Selector
            div { class: "theme-selector",
                span { class: "settings-label-title", "Theme" }
                span { class: "settings-label-desc", "Choose your panel's visual style." }
                div { class: "theme-options",
                    for (id , label) in [
                        ("midnight", "Midnight"),
                        ("cyber", "Cyber"),
                        ("crimson", "Crimson"),
                        ("slate", "Slate"),
                    ]
                    {
                        {
                            let selected = current_theme == id;
                            let swatch_class = format!("theme-swatch theme-swatch-{}", id);
                            let on_save = on_save;
                            rsx! {
                                button {
                                    class: "theme-option",
                                    "data-selected": "{selected}",
                                    onclick: move |_| {
                                        let mut theme = theme;
                                        theme.set(id.to_string());
                                        on_save.call(("theme".into(), id.to_string()));
                                    },
                                    div { class: "{swatch_class}" }
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }

            // UI Animations toggle
            div { class: "settings-row",
                div { class: "settings-label",
                    span { class: "settings-label-title", "UI Animations" }
                    span { class: "settings-label-desc",
                        "Enable micro-animations and glowing borders."
                    }
                }
                div {
                    class: "toggle-switch",
                    "data-active": "{animations}",
                    onclick: move |_| {
                        let mut animations = animations;
                        let new_val = !animations();
                        animations.set(new_val);
                        on_save.call(("animations".into(), new_val.to_string()));
                    },
                    div { class: "toggle-knob" }
                }
            }
        }
    }
}
