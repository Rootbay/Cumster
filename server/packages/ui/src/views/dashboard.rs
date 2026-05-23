use crate::auth_state::AuthState;
use crate::routes::Route;
use dioxus::prelude::*;
use lucide_dioxus::{Activity, CircleCheck, Layers, Settings, User, Users, CircleX};
use shared::models::auth::DashboardStats;
use crate::views::PremiumStyles;

pub const DASHBOARD_CSS: Asset = asset!("/assets/dashboard.css");

fn activity_dot_class(action: &str) -> &'static str {
    if action.contains("beacon") {
        "activity-dot beacon"
    } else if action.contains("Shell") || action.contains("command") {
        "activity-dot command"
    } else if action.contains("File") {
        "activity-dot file"
    } else if action.contains("logged in") {
        "activity-dot auth"
    } else if action.contains("removed") {
        "activity-dot remove"
    } else {
        "activity-dot command"
    }
}

#[component]
pub fn Dashboard() -> Element {
    let auth = use_context::<AuthState>();
    let mut stats = use_signal(DashboardStats::default);

    use_future(move || async move {
        loop {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client
                    .get(format!("{}/api/dashboard/stats", api_url))
                    .send()
                    .await
                {
                    if let Ok(s) = resp.json::<DashboardStats>().await {
                        stats.set(s);
                    }
                }
            }
            crate::sleep(std::time::Duration::from_secs(2)).await;
        }
    });

    let operator_name = auth
        .operator
        .read()
        .as_ref()
        .map(|o| o.username.clone())
        .unwrap_or_default();
    let s = stats();

    rsx! {
        PremiumStyles {}
        document::Link { rel: "stylesheet", href: DASHBOARD_CSS }

        div { class: "dashboard-page",
            // Header
            div { style: "display: flex; align-items: center; margin-bottom: 0.25rem;",
                h1 { "Dashboard" }
                span { class: "operator-badge",
                    User { size: 12 }
                    "{operator_name}"
                }
            }
            p { "System Overview & Analytics" }

            // Stats Cards
            div { class: "stats-grid",
                // Total Clients
                div { class: "stat-card",
                    div { class: "stat-card-icon amber",
                        Users { size: 20 }
                    }
                    div { class: "stat-value", "{s.total_clients}" }
                    div { class: "stat-label", "Total Clients" }
                }

                // Online
                div { class: "stat-card",
                    div { class: "stat-card-icon green",
                        CircleCheck { size: 20 }
                    }
                    div { class: "stat-value glow-green", "{s.online_clients}" }
                    div { class: "stat-label", "Online" }
                }

                // Offline
                div { class: "stat-card",
                    div { class: "stat-card-icon red",
                        CircleX { size: 20 }
                    }
                    div { class: "stat-value glow-red", "{s.offline_clients}" }
                    div { class: "stat-label", "Offline" }
                }

                // Pending Tasks
                div { class: "stat-card",
                    div { class: "stat-card-icon stone",
                        Activity { size: 20 }
                    }
                    div { class: "stat-value", "{s.pending_tasks}" }
                    div { class: "stat-label", "Pending Tasks" }
                }
            }

            // Body: Activity Feed + Quick Actions
            div { class: "dashboard-body",
                // Activity Feed
                div { class: "activity-panel",
                    h2 { "Recent Activity" }
                    div { class: "activity-list",
                        if s.recent_activity.is_empty() {
                            div { class: "activity-empty", "No activity yet" }
                        } else {
                            for entry in s.recent_activity.iter() {
                                div { class: "activity-item", key: "{entry.id}",
                                    div { class: "{activity_dot_class(&entry.action)}" }
                                    div { class: "activity-text",
                                        div { class: "activity-action", "{entry.action}" }
                                        div { class: "activity-meta",
                                            if let Some(hwid) = &entry.hwid {
                                                span { "{hwid} · " }
                                            }
                                            span { "{entry.created_at}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Quick Actions
                div { class: "quick-actions-panel",
                    h2 { "Quick Actions" }
                    Link { to: Route::Clients {}, class: "quick-action-btn",
                        Users { size: 18 }
                        "Manage Clients"
                    }
                    Link { to: Route::Builder {}, class: "quick-action-btn",
                        Layers { size: 18 }
                        "Payload Builder"
                    }
                    Link { to: Route::Settings {}, class: "quick-action-btn",
                        Settings { size: 18 }
                        "Settings"
                    }
                }
            }
        }
    }
}
