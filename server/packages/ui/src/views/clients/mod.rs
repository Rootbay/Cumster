pub mod components;
#[cfg(feature = "desktop")]
pub mod desktop;
pub mod sysinfo;
pub mod utils;

pub mod grid;
pub mod context_menu;
pub mod modals;

use crate::auth_state::AuthState;
use dioxus::prelude::*;
use shared::models::client::ClientInfo;
use std::collections::HashSet;

use utils::{is_client_online, SortColumn};
use grid::ClientsGrid;
use context_menu::ContextMenu;
use modals::{NotesModal, GroupModal, ViewModal};

#[component]
pub fn Clients() -> Element {
    let auth = use_context::<AuthState>();
    let mut clients = use_signal(|| None::<Vec<ClientInfo>>);

    use_future(move || async move {
        loop {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client.get(format!("{}/api/clients", api_url)).send().await {
                    if let Ok(list) = resp.json::<Vec<ClientInfo>>().await {
                        clients.set(Some(list));
                    }
                }
            }
            crate::sleep(std::time::Duration::from_millis(1000)).await;
        }
    });

    let mut show_menu = use_signal(|| false);
    let menu_x = use_signal(|| 0.0);
    let menu_y = use_signal(|| 0.0);
    let selected_hwid = use_signal(String::new);
    let selected_client_info = use_signal(|| None::<ClientInfo>);

    let show_notes_modal = use_signal(|| false);
    let notes_modal_hwid = use_signal(String::new);
    let notes_modal_hostname = use_signal(String::new);
    let notes_modal_text = use_signal(String::new);
    let notes_modal_loading = use_signal(|| false);
    let notes_modal_saving = use_signal(|| false);

    let show_group_modal = use_signal(|| false);
    let group_modal_hwid = use_signal(String::new);
    let group_modal_hostname = use_signal(String::new);
    let group_modal_text = use_signal(String::new);
    let group_modal_saving = use_signal(|| false);

    let show_view_modal = use_signal(|| false);
    let view_modal_type = use_signal(String::new);
    let view_modal_title = use_signal(String::new);
    let view_modal_hwid = use_signal(String::new);

    let search_query = use_signal(String::new);
    let status_filter = use_signal(|| "all");

    let selected_clients = use_signal(HashSet::<String>::new);
    let sort_column = use_signal(|| SortColumn::None);
    let sort_ascending = use_signal(|| true);

    let filtered_clients = use_memo(move || {
        let clients_ref = clients.read();
        let list = match &*clients_ref {
            Some(l) => l,
            None => return None,
        };
        let query = search_query().to_lowercase();
        let status = status_filter();
        let mut filtered: Vec<ClientInfo> = list
            .iter()
            .filter(|c| {
                let matches_query = query.is_empty()
                    || c.hwid.to_lowercase().contains(&query)
                    || c.hostname.to_lowercase().contains(&query)
                    || c.username.to_lowercase().contains(&query)
                    || c.os_version.to_lowercase().contains(&query);
                if !matches_query {
                    return false;
                }
                let is_online = is_client_online(&c.last_seen);
                match status {
                    "online" => is_online,
                    "offline" => !is_online,
                    _ => true,
                }
            })
            .cloned()
            .collect();

        let col = sort_column();
        let asc = sort_ascending();
        if col != SortColumn::None {
            filtered.sort_by(|a, b| {
                let cmp = match col {
                    SortColumn::Hostname => a.hostname.cmp(&b.hostname),
                    SortColumn::Username => a.username.cmp(&b.username),
                    SortColumn::OsVersion => a.os_version.cmp(&b.os_version),
                    SortColumn::IpAddress => a.ip_address.cmp(&b.ip_address),
                    SortColumn::GeoLocation => a.geo_location.cmp(&b.geo_location),
                    SortColumn::Group => a.group.cmp(&b.group),
                    SortColumn::Version => a.version.cmp(&b.version),
                    SortColumn::Ping => a.ping.cmp(&b.ping),
                    SortColumn::None => std::cmp::Ordering::Equal,
                };
                if asc {
                    cmp
                } else {
                    cmp.reverse()
                }
            });
        }
        Some(filtered)
    });

    rsx! {
        crate::views::PremiumStyles {}
        div {
            class: "view-container",
            style: "position: relative; height: calc(100vh - 3rem); display: flex; flex-direction: column;",
            onclick: move |_| {
                if show_menu() {
                    show_menu.set(false);
                }
            },
            ClientsGrid {
                filtered_clients: filtered_clients(),
                search_query,
                status_filter,
                selected_clients,
                sort_column,
                sort_ascending,
                show_menu,
                menu_x,
                menu_y,
                selected_hwid,
                selected_client_info,
                group_modal_hwid,
                group_modal_hostname,
                group_modal_text,
                show_group_modal,
                clients,
            }
        }

        if show_menu() {
            ContextMenu {
                show_menu,
                menu_x: menu_x(),
                menu_y: menu_y(),
                selected_hwid,
                selected_client_info,
                selected_clients,
                notes_modal_hwid,
                notes_modal_hostname,
                notes_modal_text,
                notes_modal_loading,
                show_notes_modal,
                group_modal_hwid,
                group_modal_hostname,
                group_modal_text,
                show_group_modal,
                view_modal_hwid,
                view_modal_type,
                view_modal_title,
                show_view_modal,
                clients,
            }
        }

        if show_notes_modal() {
            NotesModal {
                show_notes_modal,
                notes_modal_hwid,
                notes_modal_hostname,
                notes_modal_text,
                notes_modal_loading,
                notes_modal_saving,
            }
        }

        if show_group_modal() {
            GroupModal {
                show_group_modal,
                group_modal_hwid,
                group_modal_hostname,
                group_modal_text,
                group_modal_saving,
                clients,
            }
        }

        if show_view_modal() {
            ViewModal {
                show_view_modal,
                view_modal_title,
                view_modal_hwid,
                view_modal_type,
                selected_client_info,
            }
        }
    }
}
