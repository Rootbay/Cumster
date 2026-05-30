use crate::auth_state::AuthState;
use crate::views::clients::components::OsIcon;
use crate::views::clients::utils::{country_code_to_alpha3, format_last_seen, is_client_online, SortColumn};
use crate::tab_state::{Tab, TabState};
use dioxus::prelude::*;
use lucide_dioxus::Search;
use shared::models::client::ClientInfo;
use std::collections::HashSet;

#[component]
pub fn ClientsGrid(
    filtered_clients: Option<Vec<ClientInfo>>,
    mut search_query: Signal<String>,
    mut status_filter: Signal<&'static str>,
    mut selected_clients: Signal<HashSet<String>>,
    mut sort_column: Signal<SortColumn>,
    mut sort_ascending: Signal<bool>,
    mut show_menu: Signal<bool>,
    mut menu_x: Signal<f64>,
    mut menu_y: Signal<f64>,
    mut selected_hwid: Signal<String>,
    mut selected_client_info: Signal<Option<ClientInfo>>,
    mut group_modal_hwid: Signal<String>,
    mut group_modal_hostname: Signal<String>,
    mut group_modal_text: Signal<String>,
    mut show_group_modal: Signal<bool>,
    clients: Signal<Option<Vec<ClientInfo>>>,
) -> Element {
    let mut tick = use_signal(|| 0);
    use_future(move || async move {
        loop {
            crate::sleep(std::time::Duration::from_secs(1)).await;
            tick += 1;
        }
    });
    
    // Read the tick to force re-evaluation of relative timestamps
    let _ = tick();

    rsx! {
        div {
            class: "h-full flex flex-col",
            
            // Toolbar (Search + Filters + Count)
            div {
                class: "flex items-center gap-3 px-4 py-2.5 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)] z-10",
                
                // Search Input
                div {
                    class: "flex items-center gap-2 flex-1",
                    Search { size: 13, style: "color: var(--text-secondary);" }
                    input {
                        r#type: "text",
                        placeholder: "Search clients...",
                        value: "{search_query}",
                        oninput: move |e| search_query.set(e.value().clone()),
                        class: "bg-transparent border-none outline-none text-xs text-[var(--text-primary)] flex-1",
                    }
                }
                
                // Status Filters
                div {
                    class: "flex items-center gap-1",
                    for filter in ["all", "online", "offline"] {
                        {
                            let is_active = status_filter() == filter;
                            let bg = if is_active { "var(--accent-dim)" } else { "transparent" };
                            let color = if is_active { "var(--accent)" } else { "var(--text-secondary)" };
                            
                            rsx! {
                                button {
                                    key: "{filter}",
                                    onclick: move |_| status_filter.set(filter),
                                    class: "px-2.5 py-1 rounded text-[10px] font-medium uppercase tracking-wide transition-colors border-none cursor-pointer outline-none hover:text-[var(--text-primary)]",
                                    style: "background: {bg}; color: {color};",
                                    "{filter}"
                                }
                            }
                        }
                    }
                }
                
                // Total Count badge
                if let Some(ref filtered) = filtered_clients {
                    div {
                        class: "font-mono text-[10px] text-[var(--text-secondary)]",
                        "{filtered.len()} / {clients.read().as_ref().map_or(0, |l| l.len())}"
                    }
                }
            }

            // Client Table
            div {
                class: "flex-1 overflow-auto bg-transparent",
                match &filtered_clients {
                    Some(filtered_list) => {
                        if filtered_list.is_empty() {
                            rsx! {
                                div { class: "p-12 text-center text-[var(--text-secondary)] text-[13px]",
                                    "No connected clients match your criteria."
                                }
                            }
                        } else {
                            rsx! {
                                table { class: "w-full text-left",
                                    thead {
                                        tr {
                                            style: "border-bottom: 1px solid var(--border-subtle);",
                                            
                                            // Checkbox Column
                                            th {
                                                class: "w-8 px-3 py-2",
                                                input {
                                                    r#type: "checkbox",
                                                    class: "custom-checkbox",
                                                    checked: selected_clients().len() == filtered_list.len() && !filtered_list.is_empty(),
                                                    onchange: {
                                                        let hwids: Vec<String> = filtered_list.iter().map(|c| c.hwid.clone()).collect();
                                                        move |e| {
                                                            let mut selected = selected_clients.write();
                                                            if e.checked() {
                                                                selected.clear();
                                                                for h in hwids.iter() {
                                                                    selected.insert(h.clone());
                                                                }
                                                            } else {
                                                                selected.clear();
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            
                                            // Headers
                                            for (label, col) in [
                                                ("USERNAME", SortColumn::Username),
                                                ("HOSTNAME", SortColumn::Hostname),
                                                ("OS", SortColumn::OsVersion),
                                                ("IP", SortColumn::IpAddress),
                                                ("COUNTRY", SortColumn::GeoLocation),
                                                ("PING", SortColumn::Ping),
                                                ("LAST SEEN", SortColumn::None),
                                                ("STATUS", SortColumn::None),
                                            ] {
                                                th {
                                                    key: "{label}",
                                                    onclick: move |_| {
                                                        if col != SortColumn::None {
                                                            if sort_column() == col {
                                                                    sort_ascending.set(!sort_ascending());
                                                            } else {
                                                                    sort_column.set(col);
                                                                    sort_ascending.set(true);
                                                            }
                                                        }
                                                    },
                                                    class: format!("px-3 py-2 text-left text-[10px] font-semibold tracking-wider uppercase text-[var(--text-secondary)] select-none {}", if col != SortColumn::None { "cursor-pointer" } else { "" }),
                                                    "{label}"
                                                    if col != SortColumn::None && sort_column() == col {
                                                        span { class: "ml-1 text-[9px] text-[var(--accent)]",
                                                            if sort_ascending() { "▲" } else { "▼" }
                                                        }
                                                    }
                                                }
                                            }
                                            
                                            // Empty th for Action Column
                                            th { class: "w-20 px-3 py-2" }
                                        }
                                    }
                                    tbody {
                                        for client in filtered_list {
                                            {
                                                let hwid = client.hwid.clone();
                                                let hostname = client.hostname.clone();
                                                let is_selected = selected_clients().contains(&hwid);
                                                let is_online = is_client_online(&client.last_seen);
                                                let status_text = if is_online { "online" } else { "offline" };
                                                let ping_color = if client.ping.unwrap_or(999) < 25 { "var(--status-online)" } else { "var(--severity-medium)" };
                                                let country_code = client.country_code.as_deref().unwrap_or("??").to_uppercase();
                                                let country_name = client.geo_location.as_deref().unwrap_or("Unknown Country");
                                                let status_color = if is_online { "var(--status-online)" } else { "var(--status-offline)" };
                                                
                                                rsx! {
                                                    tr {
                                                        key: "{hwid}",
                                                        class: format!("client-row {}", if is_selected { "selected bg-[var(--surface-hover)]" } else { "" }),
                                                        style: "border-bottom: 1px solid var(--border-subtle); height: 36px; cursor: pointer;",
                                                        
                                                        onclick: {
                                                            let hwid = hwid.clone();
                                                            move |e| {
                                                                let mut selected = selected_clients.write();
                                                                if e.modifiers().contains(Modifiers::CONTROL) {
                                                                    if selected.contains(&hwid) {
                                                                        selected.remove(&hwid);
                                                                    } else {
                                                                        selected.insert(hwid.clone());
                                                                    }
                                                                } else {
                                                                    selected.clear();
                                                                    selected.insert(hwid.clone());
                                                                }
                                                            }
                                                        },
                                                        
                                                        oncontextmenu: {
                                                            let hwid = hwid.clone();
                                                            let client_info = client.clone();
                                                            move |e| {
                                                                e.prevent_default();
                                                                let mut selected = selected_clients.write();
                                                                if !selected.contains(&hwid) {
                                                                    selected.clear();
                                                                    selected.insert(hwid.clone());
                                                                }
                                                                selected_hwid.set(hwid.clone());
                                                                selected_client_info.set(Some(client_info.clone()));
                                                                menu_x.set(e.client_coordinates().x);
                                                                menu_y.set(e.client_coordinates().y);
                                                                show_menu.set(true);
                                                            }
                                                        },
                                                        
                                                        // 1. Checkbox
                                                        td {
                                                            class: "px-3 py-1",
                                                            onclick: move |e| e.stop_propagation(),
                                                            input {
                                                                r#type: "checkbox",
                                                                class: "custom-checkbox",
                                                                checked: is_selected,
                                                                onchange: {
                                                                    let hwid = hwid.clone();
                                                                    move |e| {
                                                                        let mut selected = selected_clients.write();
                                                                        if e.checked() {
                                                                            selected.insert(hwid.clone());
                                                                        } else {
                                                                            selected.remove(&hwid);
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        
                                                        // 2. Username
                                                        td { class: "px-3 py-1",
                                                            span { class: "text-xs font-medium text-[var(--text-primary)]",
                                                                "{client.username}"
                                                            }
                                                        }
                                                        
                                                        // 3. Hostname
                                                        td { class: "px-3 py-1",
                                                            span { class: "text-xs text-[var(--text-primary)] opacity-80",
                                                                "{hostname}"
                                                            }
                                                        }
                                                        
                                                        // 5. OS
                                                        td { class: "px-3 py-1",
                                                            span { class: "font-mono text-[11px] text-[var(--text-secondary)]",
                                                                "{client.os_version}"
                                                            }
                                                        }
                                                        
                                                        // 6. IP
                                                        td { class: "px-3 py-1",
                                                            span { class: "font-mono text-[11px] text-[var(--text-primary)]",
                                                                "{client.ip_address.as_deref().unwrap_or(\"-\")}"
                                                            }
                                                        }
                                                        
                                                        // 7. Country
                                                        td { class: "px-3 py-1",
                                                            span {
                                                                class: "text-[10px] px-1.5 py-0.5 rounded font-medium",
                                                                style: "background: rgba(255,255,255,0.05); color: var(--text-secondary); cursor: help;",
                                                                title: "{country_name}",
                                                                "{country_code}"
                                                            }
                                                        }
                                                        
                                                        // 8. Ping
                                                        td { class: "px-3 py-1",
                                                            span {
                                                                class: "font-mono text-[11px]",
                                                                style: "color: {ping_color};",
                                                                if let Some(val) = client.ping {
                                                                    "{val}ms"
                                                                } else {
                                                                    "—"
                                                                }
                                                            }
                                                        }
                                                        
                                                        // 9. Last Seen
                                                        td { class: "px-3 py-1",
                                                            span { class: "font-mono text-[11px] text-[var(--text-secondary)]",
                                                                "{format_last_seen(&client.last_seen)}"
                                                            }
                                                        }
                                                        
                                                        // 10. Status
                                                        td { class: "px-3 py-1",
                                                            div {
                                                                class: "flex items-center gap-1.5",
                                                                span { class: "status-dot {status_text}" }
                                                                span {
                                                                    class: "text-[10px] font-medium capitalize",
                                                                    style: "color: {status_color};",
                                                                    "{status_text}"
                                                                }
                                                            }
                                                        }
                                                        
                                                        // 11. Open Quick-Action button
                                                        td {
                                                            class: "px-3 py-1",
                                                            onclick: move |e| e.stop_propagation(),
                                                            button {
                                                                onclick: {
                                                                    let hwid = hwid.clone();
                                                                    let username = client.username.clone();
                                                                    move |_| {
                                                                        // Open default shell tab directly
                                                                        let tab_state = use_context::<TabState>();
                                                                        tab_state.open_client_tool(&hwid, &username, &hostname, "shell");
                                                                    }
                                                                },
                                                                class: "flex items-center gap-1 px-2 py-1 rounded text-[10px] transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] border-none outline-none bg-transparent cursor-pointer",
                                                                lucide_dioxus::ExternalLink { size: 11 }
                                                                "Open"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    None => {
                        rsx! {
                            div { class: "p-8 text-center text-[var(--text-secondary)] text-xs",
                                "Loading client catalog..."
                            }
                        }
                    }
                }
            }
        }
    }
}
