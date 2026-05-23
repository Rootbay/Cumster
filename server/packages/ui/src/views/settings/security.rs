use dioxus::prelude::*;
use lucide_dioxus::Lock;

#[component]
pub fn SecurityCard(
    two_factor: Signal<bool>,
    notifications: Signal<bool>,
    on_save: EventHandler<(String, String)>,
) -> Element {
    rsx! {
        div { class: "settings-card",
            div { class: "settings-card-header",
                Lock { color: "#a8a29e", size: 20 }
                h3 { class: "settings-card-title", "Security & Access" }
            }
            div { class: "settings-row",
                div { class: "settings-label",
                    span { class: "settings-label-title", "Two-Factor Authentication" }
                    span { class: "settings-label-desc",
                        "Require 2FA for all operators."
                    }
                }
                div {
                    class: "toggle-switch",
                    "data-active": "{two_factor}",
                    onclick: move |_| {
                        let mut two_factor = two_factor;
                        let new_val = !two_factor();
                        two_factor.set(new_val);
                        on_save.call(("two_factor".into(), new_val.to_string()));
                    },
                    div { class: "toggle-knob" }
                }
            }
            div { class: "settings-row",
                div { class: "settings-label",
                    span { class: "settings-label-title", "Operator Notifications" }
                    span { class: "settings-label-desc",
                        "Notify when a new client connects."
                    }
                }
                div {
                    class: "toggle-switch",
                    "data-active": "{notifications}",
                    onclick: move |_| {
                        let mut notifications = notifications;
                        let new_val = !notifications();
                        notifications.set(new_val);
                        on_save.call(("notifications".into(), new_val.to_string()));
                    },
                    div { class: "toggle-knob" }
                }
            }
        }
    }
}
