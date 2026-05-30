use crate::tab_state::{Tab, TabState};
use dioxus::prelude::*;
use lucide_dioxus::{LayoutDashboard, Users, Wrench, Settings};

#[component]
pub fn Sidebar() -> Element {
    let tab_state = use_context::<TabState>();
    let active = tab_state.active_tab.read().clone();

    let items = vec![
        ("dashboard", "Dashboard", "dashboard"),
        ("clients", "Clients", "clients"),
        ("builder", "Builder", "builder"),
        ("settings", "Settings", "settings"),
    ];

    rsx! {
        div {
            class: "w-14 flex flex-col items-center py-3 gap-1 select-none",
            style: "background: var(--surface-solid); border-right: 1px solid var(--border-subtle); z-index: 40; position: relative;",
            
            for (id, label, tab_type) in items {
                {
                    let is_active = active == id || active.starts_with(&(id.to_owned() + "-"));
                    let bg = if is_active { "var(--accent-dim)" } else { "transparent" };
                    let color = if is_active { "var(--accent)" } else { "var(--text-secondary)" };
                    let stroke_width = if is_active { 2 } else { 1 };
                    
                    rsx! {
                        button {
                            key: "{id}",
                            onclick: move |_| {
                                tab_state.open_tab(Tab {
                                    id: id.to_string(),
                                    title: label.to_string(),
                                    tab_type: tab_type.to_string(),
                                    client_hwid: None,
                                    client_username: None,
                                    client_hostname: None,
                                });
                            },
                            class: "relative w-10 h-10 flex items-center justify-center rounded transition-all duration-200 group",
                            style: "background: {bg}; color: {color}; outline: none; border: none; cursor: pointer;",
                            title: "{label}",
                            
                            if is_active {
                                div {
                                    class: "absolute left-0 top-1/2 -translate-y-1/2 w-0.5 h-5 rounded-r",
                                    style: "background: var(--accent);"
                                }
                            }
                            
                            match id {
                                "dashboard" => rsx! { LayoutDashboard { size: 18, stroke_width: stroke_width } },
                                "clients" => rsx! { Users { size: 18, stroke_width: stroke_width } },
                                "builder" => rsx! { Wrench { size: 18, stroke_width: stroke_width } },
                                "settings" => rsx! { Settings { size: 18, stroke_width: stroke_width } },
                                _ => rsx! { LayoutDashboard { size: 18, stroke_width: stroke_width } }
                            }
                            
                            div {
                                class: "absolute left-full ml-2 px-2 py-1 rounded text-[11px] font-medium whitespace-nowrap opacity-0 group-hover:opacity-100 transition-opacity pointer-events-none",
                                style: "background: var(--surface-solid); border: 1px solid var(--border-subtle); color: var(--text-primary); z-index: 100;",
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    }
}
