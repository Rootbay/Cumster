use dioxus::prelude::*;
use lucide_dioxus::{ChevronDown, Check};

#[derive(Clone, PartialEq)]
pub struct DropdownOption {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
}

impl DropdownOption {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct DropdownProps {
    pub options: Vec<DropdownOption>,
    pub selected_id: String,
    pub on_select: EventHandler<String>,
    #[props(default)]
    pub disabled: bool,
    #[props(default)]
    pub placeholder: Option<String>,
    #[props(default)]
    pub custom_button_content: Option<Element>,
    #[props(default)]
    pub menu_width: Option<String>,
    #[props(default)]
    pub button_class: Option<String>,
    #[props(default)]
    pub right_align: bool,
}

#[component]
pub fn Dropdown(props: DropdownProps) -> Element {
    let mut is_open = use_signal(|| false);

    let default_btn_class = if props.disabled {
        "flex items-center justify-between w-full px-3 py-1.5 text-sm bg-transparent border border-[var(--border-subtle)] rounded-[2px] text-[var(--text-secondary)] opacity-50 cursor-not-allowed"
    } else if is_open() {
        "flex items-center justify-between w-full px-3 py-1.5 text-sm bg-[var(--surface-hover)] border border-[var(--border-subtle)] rounded-[2px] text-[var(--text-primary)] transition-colors"
    } else {
        "flex items-center justify-between w-full px-3 py-1.5 text-sm bg-transparent border border-[var(--border-subtle)] rounded-[2px] text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)] transition-colors"
    };

    let btn_class = props.button_class.clone().unwrap_or_else(|| default_btn_class.to_string());

    rsx! {
        div {
            class: "relative inline-block text-left",
            // Button
            button {
                class: "{btn_class}",
                disabled: props.disabled,
                onclick: move |e| {
                    e.stop_propagation();
                    if !props.disabled { is_open.set(!is_open()) }
                },
                
                if let Some(custom) = props.custom_button_content.clone() {
                    {custom}
                } else {
                    div {
                        class: "flex items-center justify-between w-full gap-2",
                        span {
                            class: "truncate",
                            if let Some(selected_opt) = props.options.iter().find(|o| o.id == props.selected_id) {
                                "{selected_opt.title}"
                            } else if let Some(p) = &props.placeholder {
                                "{p}"
                            } else {
                                "Select..."
                            }
                        }
                        ChevronDown { size: 14, class: "opacity-70 flex-shrink-0" }
                    }
                }
            }

            // Menu and Overlay
            if is_open() {
                // Invisible overlay to catch clicks outside
                div {
                    class: "fixed inset-0 z-[90]",
                    onclick: move |e| {
                        e.stop_propagation();
                        is_open.set(false);
                    },
                }

                div {
                    class: if props.right_align {
                        "absolute right-0 mt-1 origin-top-right flex flex-col max-h-[220px] overflow-y-auto z-[100] gap-0.5 context-menu-animate"
                    } else {
                        "absolute left-0 mt-1 origin-top-left flex flex-col max-h-[220px] overflow-y-auto z-[100] gap-0.5 context-menu-animate"
                    },
                    style: if let Some(w) = &props.menu_width { 
                        "width: {w}; background: var(--surface-solid); backdrop-filter: blur(24px); -webkit-backdrop-filter: blur(24px); border: 1px solid var(--border-subtle); border-radius: 2px; padding: 4px; box-shadow: 0 8px 32px rgba(0, 0, 0, 0.4);" 
                    } else { 
                        "min-width: 100%; background: var(--surface-solid); backdrop-filter: blur(24px); -webkit-backdrop-filter: blur(24px); border: 1px solid var(--border-subtle); border-radius: 2px; padding: 4px; box-shadow: 0 8px 32px rgba(0, 0, 0, 0.4);" 
                    },

                    for opt in props.options.clone() {
                        button {
                            key: "{opt.id}",
                            class: if opt.id == props.selected_id {
                                "flex flex-col items-start px-2.5 py-1.5 text-xs text-left w-full rounded-[2px] transition-colors cursor-pointer bg-[var(--accent-dim)] text-[var(--accent)] border-none outline-none"
                            } else {
                                "flex flex-col items-start px-2.5 py-1.5 text-xs text-left w-full rounded-[2px] transition-colors cursor-pointer bg-transparent text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)] border-none outline-none"
                            },
                            onclick: {
                                let id = opt.id.clone();
                                move |e| {
                                    e.stop_propagation();
                                    is_open.set(false);
                                    props.on_select.call(id.clone());
                                }
                            },
                            div { class: "flex w-full items-center justify-between gap-2",
                                span { class: if opt.id == props.selected_id { "font-medium" } else { "font-normal" }, "{opt.title}" }
                                if opt.id == props.selected_id {
                                    Check { size: 12, class: "flex-shrink-0", style: "color: var(--accent);" }
                                }
                            }
                            if let Some(desc) = &opt.description {
                                span { class: "text-[10px] text-[var(--text-secondary)] mt-0.5 opacity-80", "{desc}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
