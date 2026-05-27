use crate::auth_state::AuthState;
use crate::views::clients::components::OsIcon;
use crate::views::clients::utils::{country_code_to_alpha3, format_last_seen, is_client_online, SortColumn};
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
        div { class: "glass-panel clients-panel",
            div { class: "clients-panel-header",
                h2 { "Clients" }
                div { class: "clients-controls-bar",
                    div { class: "search-input-wrapper",
                        span { class: "search-icon-left",
                            Search { size: 16 }
                        }
                        input {
                            class: "clients-search-input",
                            placeholder: "Search clients by HWID, Hostname, Username, or OS...",
                            value: "{search_query}",
                            oninput: move |e| search_query.set(e.value().clone()),
                        }
                        if !search_query().is_empty() {
                            button {
                                class: "search-clear-btn",
                                onclick: move |_| search_query.set(String::new()),
                                "×"
                            }
                        }
                    }
                    div { class: "status-filter-tabs",
                        button {
                            class: if status_filter() == "all" { "filter-tab-btn active" } else { "filter-tab-btn" },
                            onclick: move |_| status_filter.set("all"),
                            "All"
                        }
                        button {
                            class: if status_filter() == "online" { "filter-tab-btn active" } else { "filter-tab-btn" },
                            onclick: move |_| status_filter.set("online"),
                            span { style: "width: 6px; height: 6px; border-radius: 50%; background: #34d399; display: inline-block; box-shadow: 0 0 6px #34d399;" }
                            "Online"
                        }
                        button {
                            class: if status_filter() == "offline" { "filter-tab-btn active" } else { "filter-tab-btn" },
                            onclick: move |_| status_filter.set("offline"),
                            span { style: "width: 6px; height: 6px; border-radius: 50%; background: #ef4444; display: inline-block;" }
                            "Offline"
                        }
                    }
                }
            }
            div { class: "clients-table-wrapper",
                match &filtered_clients {
                    Some(filtered_list) => {
                        if filtered_list.is_empty() {
                            rsx! {
                                div { style: "margin: 1.5rem; padding: 3rem; text-align: center; background: rgba(255,255,255,0.02); border: 1px dashed rgba(255,255,255,0.1); border-radius: 12px;",
                                    if clients.read().as_ref().is_none_or(|l| l.is_empty()) {
                                        "No clients currently connected."
                                    } else {
                                        "No clients match your search query."
                                    }
                                }
                            }
                        } else {
                            rsx! {
                                table { style: "width: 100%; margin-top: 0; border-collapse: separate; border-spacing: 0; text-align: left;",
                                    thead {
                                        tr {
                                            for (label , col) in [
                                                ("Location", SortColumn::GeoLocation),
                                                ("IP", SortColumn::IpAddress),
                                                ("Username", SortColumn::Username),
                                                ("Group", SortColumn::Group),
                                                ("OS", SortColumn::OsVersion),
                                                ("Ping", SortColumn::Ping),
                                                ("Version", SortColumn::Version),
                                            ]
                                            {
                                                th {
                                                    style: "padding: 1.2rem; color: #94a3b8; font-weight: 600; text-transform: uppercase; font-size: 0.85rem; letter-spacing: 1px; border-bottom: 1px solid rgba(255,255,255,0.1); cursor: pointer; user-select: none;",
                                                    onclick: move |_| {
                                                        if sort_column() == col {
                                                            sort_ascending.set(!sort_ascending());
                                                        } else {
                                                            sort_column.set(col);
                                                            sort_ascending.set(true);
                                                        }
                                                    },
                                                    "{label} "
                                                    if sort_column() == col {
                                                        span {
                                                            if sort_ascending() {
                                                                "↑"
                                                            } else {
                                                                "↓"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            th { style: "padding: 1.2rem; color: #94a3b8; font-weight: 600; text-transform: uppercase; font-size: 0.85rem; letter-spacing: 1px; border-bottom: 1px solid rgba(255,255,255,0.1);",
                                                "Last Seen"
                                            }
                                        }
                                    }
                                    tbody {
                                        for client in filtered_list {
                                            tr {
                                                key: "{client.hwid}",
                                                class: "table-row",
                                                style: if selected_clients().contains(&client.hwid) { "background: rgba(217, 119, 6, 0.16); border-left: 3px solid #d97706; cursor: pointer; transition: background 0.1s;" } else { "background: rgba(255,255,255,0.015); border-left: 3px solid transparent; cursor: pointer; transition: background 0.1s;" },
                                                onclick: {
                                                    let hwid = client.hwid.clone();
                                                    move |evt| {
                                                        let mut selected = selected_clients.write();
                                                        if evt.modifiers().contains(Modifiers::CONTROL) {
                                                            if selected.contains(&hwid) {
                                                                selected.remove(&hwid);
                                                            } else {
                                                                selected.insert(hwid.clone());
                                                            }
                                                        } else {
                                                            if selected.contains(&hwid) && selected.len() == 1 {
                                                                selected.remove(&hwid);
                                                            } else {
                                                                selected.clear();
                                                                selected.insert(hwid.clone());
                                                            }
                                                        }
                                                    }
                                                },
                                                oncontextmenu: {
                                                    let hwid = client.hwid.clone();
                                                    let client_info = client.clone();
                                                    move |evt| {
                                                        evt.prevent_default();
                                                        if !selected_clients.read().contains(&hwid) {
                                                            let mut selected = selected_clients.write();
                                                            selected.clear();
                                                            selected.insert(hwid.clone());
                                                        }

                                                        selected_hwid.set(hwid.clone());
                                                        selected_client_info.set(Some(client_info.clone()));
                                                        menu_x.set(evt.client_coordinates().x);
                                                        menu_y.set(evt.client_coordinates().y);
                                                        show_menu.set(true);
                                                    }
                                                },
                                                // 1. Location
                                                td { style: "padding: 1.2rem; border-bottom: 1px solid rgba(255,255,255,0.05); color: #cbd5e1;",
                                                    {
                                                        let api_url = AuthState::api_url();
                                                        let code_lower = client.country_code.as_deref().map(|c| c.to_lowercase());
                                                        let alpha3 = client.country_code.as_deref().map(country_code_to_alpha3).unwrap_or("UNK");
                                                        let full_loc = client.geo_location.as_deref().unwrap_or("Unknown");
                                                        let display_text = alpha3.to_string();
                                                        
                                                        rsx! {
                                                            div {
                                                                style: "display: flex; align-items: center; gap: 8px;",
                                                                title: "{full_loc}",
                                                                if let Some(ref code) = code_lower {
                                                                    img {
                                                                        src: "{api_url}/assets/flags/{code}.png",
                                                                        style: "width: 16px; height: 12px; border-radius: 1px; object-fit: cover; box-shadow: 0 1px 3px rgba(0,0,0,0.3);"
                                                                    }
                                                                } else {
                                                                    img {
                                                                        src: "{api_url}/assets/flags/unknown.png",
                                                                        style: "width: 16px; height: 12px; border-radius: 1px; object-fit: cover; box-shadow: 0 1px 3px rgba(0,0,0,0.3);"
                                                                    }
                                                                }
                                                                span { "{display_text}" }
                                                            }
                                                        }
                                                    }
                                                }
                                                // 2. IP
                                                td { style: "padding: 1.2rem; border-bottom: 1px solid rgba(255,255,255,0.05); font-family: 'Inter', monospace; color: #cbd5e1;",
                                                    "{client.ip_address.as_deref().unwrap_or(\"-\")}"
                                                }
                                                // 3. Username
                                                td { style: "padding: 1.2rem; border-bottom: 1px solid rgba(255,255,255,0.05); color: #cbd5e1;",
                                                    "{client.username}"
                                                }
                                                // 4. Group
                                                td { style: "padding: 1.2rem; border-bottom: 1px solid rgba(255,255,255,0.05);",
                                                    span {
                                                        style: "font-size: 0.75rem; font-weight: 600; padding: 2px 8px; border-radius: 4px; background: rgba(217, 119, 6, 0.1); color: #fbbf24; border: 1px solid rgba(217, 119, 6, 0.2); cursor: pointer;",
                                                        onclick: {
                                                            let hwid = client.hwid.clone();
                                                            let hostname = client.hostname.clone();
                                                            let group = client.group.clone().unwrap_or_else(|| "Default".to_string());
                                                            move |e| {
                                                                e.stop_propagation();
                                                                group_modal_hwid.set(hwid.clone());
                                                                group_modal_hostname.set(hostname.clone());
                                                                group_modal_text.set(group.clone());
                                                                show_group_modal.set(true);
                                                            }
                                                        },
                                                        "{client.group.as_deref().unwrap_or(\"Default\")}"
                                                    }
                                                }
                                                // 5. OS
                                                td { style: "padding: 1.2rem; border-bottom: 1px solid rgba(255,255,255,0.05);",
                                                    div {
                                                        style: "display: inline-flex; align-items: center; justify-content: center; width: 24px; height: 24px;",
                                                        title: "{client.os_version}",
                                                        OsIcon { os_version: client.os_version.clone() }
                                                    }
                                                }
                                                // 6. Ping
                                                td { style: "padding: 1.2rem; border-bottom: 1px solid rgba(255,255,255,0.05);",
                                                    {
                                                        let is_online = is_client_online(&client.last_seen);
                                                        let (ping_color, ping_bg, ping_border, ping_text) = if !is_online {
                                                            ("#94a3b8", "rgba(255,255,255,0.04)", "rgba(255,255,255,0.08)", "Offline".to_string())
                                                        } else {
                                                            match client.ping {
                                                                Some(val) => {
                                                                    if val < 100 {
                                                                        ("#34d399", "rgba(52, 211, 153, 0.08)", "rgba(52, 211, 153, 0.2)", format!("{} ms", val))
                                                                    } else if val < 300 {
                                                                        ("#fbbf24", "rgba(251, 191, 36, 0.08)", "rgba(251, 191, 36, 0.2)", format!("{} ms", val))
                                                                    } else {
                                                                        ("#f87171", "rgba(248, 113, 113, 0.08)", "rgba(248, 113, 113, 0.2)", format!("{} ms", val))
                                                                    }
                                                                },
                                                                None => {
                                                                    // Fallback if online but ping is missing
                                                                    ("#94a3b8", "rgba(255,255,255,0.04)", "rgba(255,255,255,0.08)", "-".to_string())
                                                                }
                                                            }
                                                        };
                                                        
                                                        rsx! {
                                                            span {
                                                                style: "font-family: 'Inter', monospace; font-size: 0.75rem; font-weight: 600; padding: 2px 8px; border-radius: 4px; color: {ping_color}; background: {ping_bg}; border: 1px solid {ping_border};",
                                                                "{ping_text}"
                                                            }
                                                        }
                                                    }
                                                }
                                                // 7. Version
                                                td { style: "padding: 1.2rem; border-bottom: 1px solid rgba(255,255,255,0.05);",
                                                    span {
                                                        style: "font-family: 'Inter', monospace; font-size: 0.75rem; padding: 2px 6px; border-radius: 4px; background: rgba(255, 255, 255, 0.04); color: #94a3b8; border: 1px solid rgba(255, 255, 255, 0.08);",
                                                        "v{client.version.as_deref().unwrap_or(\"0.1.0\")}"
                                                    }
                                                }
                                                // 8. Last Seen
                                                td { style: "padding: 1.2rem; border-bottom: 1px solid rgba(255,255,255,0.05);",
                                                    {
                                                        let is_online = is_client_online(&client.last_seen);
                                                        let last_seen_text = format_last_seen(&client.last_seen);
                                                        let text_color = if is_online { "#34d399" } else { "#94a3b8" };
                                                        rsx! {
                                                            div { style: "display: flex; align-items: center; gap: 8px;",
                                                                if is_online {
                                                                    span { class: "status-dot-pulse" }
                                                                } else {
                                                                    span { style: "width: 8px; height: 8px; border-radius: 50%; background: #ef4444; display: inline-block;" }
                                                                }
                                                                span { style: "color: {text_color}; font-weight: 500; font-size: 0.9rem;", "{last_seen_text}" }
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
                            div { style: "margin: 1.5rem; padding: 2rem; text-align: center; color: #d97706;",
                                "Loading clients..."
                            }
                        }
                    }
                }
            }
        }
    }
}
