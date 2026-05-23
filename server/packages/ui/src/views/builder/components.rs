use dioxus::prelude::*;

#[component]
pub fn ValidatedField(
    label: String,
    value: String,
    disabled: bool,
    error: Option<&'static str>,
    on_change: EventHandler<String>,
) -> Element {
    // Visual styling with dynamic dark mode border/glow for validation errors
    let border_style = if error.is_some() {
        "border: 1px solid #f87171 !important; box-shadow: 0 0 0 2px rgba(248, 113, 113, 0.15) !important; background: rgba(239, 68, 68, 0.05) !important;"
    } else {
        ""
    };

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 6px; position: relative;",
            label { style: "font-size: 0.8rem; color: var(--text-muted); font-weight: 600; text-transform: uppercase; letter-spacing: 0.5px;", "{label}" }
            input {
                class: "premium-input",
                style: "padding: 10px 12px; font-size: 0.9rem; {border_style}",
                value: "{value}",
                disabled: disabled,
                oninput: move |e| on_change.call(e.value()),
            }
            if let Some(err_msg) = error {
                div { 
                    style: "color: #f87171; font-size: 0.72rem; font-weight: 500; margin-top: 3px; display: flex; align-items: center; gap: 4px;",
                    span { "⚠" }
                    span { "{err_msg}" }
                }
            }
        }
    }
}
