use crate::auth_state::AuthState;
use dioxus::prelude::*;
use shared::models::auth::DashboardStats;
use crate::views::PremiumStyles;

mod stats_grid;
mod analytics;
mod activity;
mod overview;

use stats_grid::StatsGrid;
use analytics::AnalyticsCard;
use activity::RecentActivity;
use overview::SystemOverview;

#[component]
pub fn Dashboard() -> Element {
    let auth = use_context::<AuthState>();
    
    let mut stats = use_signal(DashboardStats::default);
    let mut clients_list = use_signal(Vec::<shared::models::client::ClientInfo>::new);
    
    // Poll stats (every 2s)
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

    // Poll clients list (every 3s)
    use_future(move || async move {
        loop {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client
                    .get(format!("{}/api/clients", api_url))
                    .send()
                    .await
                {
                    if let Ok(list) = resp.json::<Vec<shared::models::client::ClientInfo>>().await {
                        clients_list.set(list);
                    }
                }
            }
            crate::sleep(std::time::Duration::from_secs(3)).await;
        }
    });

    rsx! {
        PremiumStyles {}
        
        div {
            class: "h-full overflow-y-auto p-5",
            
            // Stats Grid card list
            StatsGrid { stats }

            // Middle Row (Analytics Chart/Geo & Recent Activity)
            div {
                class: "grid grid-cols-3 gap-3",
                
                // Geo / Stats Dynamic Chart Tab Card
                AnalyticsCard { clients_list }

                // Recent Activity Feed
                RecentActivity { stats }
            }

            // Bottom Row (System Overview Connected Clients)
            SystemOverview { clients_list }
        }
    }
}
