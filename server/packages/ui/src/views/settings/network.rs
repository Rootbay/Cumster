use dioxus::prelude::*;
use lucide_dioxus::Network;

#[component]
pub fn NetworkCard(
    port: Signal<String>,
    saving: bool,
    on_save: EventHandler<(String, String)>,
    on_restart: EventHandler<()>,
    on_error: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "settings-card",
            div { class: "settings-card-header",
                Network { color: "#34d399", size: 20 }
                h3 { class: "settings-card-title", "Network Configuration" }
            }
            div { class: "settings-input-group",
                label { class: "settings-label-title", "QUIC Binding Port" }
                input {
                    class: "settings-input",
                    value: "{port}",
                    oninput: move |e| {
                        let mut port = port;
                        port.set(e.value());
                    },
                    placeholder: "e.g., 4433",
                }
                span { class: "settings-label-desc",
                    "The port your server listens on for incoming QUIC connections."
                }
            }
            button {
                class: "settings-btn-primary",
                style: "margin-top: 0.5rem;",
                disabled: saving,
                onclick: move |_| {
                    let port_val = port();
                    // Validate port
                    if let Ok(p) = port_val.parse::<u16>() {
                        if p > 0 {
                            on_save.call(("quic_port".into(), port_val));
                            on_restart.call(());
                        }
                    } else {
                        on_error.call("Invalid port number".into());
                    }
                },
                if saving {
                    "Saving..."
                } else {
                    "Save & Restart Listener"
                }
            }
        }
    }
}
