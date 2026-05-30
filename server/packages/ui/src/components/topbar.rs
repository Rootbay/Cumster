use crate::auth_state::AuthState;
use dioxus::prelude::*;
use shared::models::auth::DashboardStats;

#[component]
pub fn TopBar() -> Element {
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

    let s = stats();

    rsx! {
        div {
            class: "h-10 flex items-center justify-between px-4 select-none",
            style: "background: var(--surface-solid); border-bottom: 1px solid var(--border-subtle); z-index: 50; position: relative;",
            
            div { class: "flex items-center gap-2",
                span {
                    class: "text-xs font-semibold tracking-widest uppercase",
                    style: "color: var(--text-primary); font-size: 13px;",
                    "Cumster"
                }
                span {
                    class: "px-1.5 py-0.5 rounded text-[10px] font-mono font-medium",
                    style: "background: var(--accent-dim); color: var(--accent);",
                    "v2.1.4"
                }
            }

            div { class: "flex items-center gap-4",
                StatusBadge { label: "TOTAL".to_string(), value: s.total_clients as usize, color: "var(--text-secondary)".to_string(), dot: false }
                div { style: "width: 1px; height: 16px; background: var(--border-subtle);" }
                StatusBadge { label: "ONLINE".to_string(), value: s.online_clients as usize, color: "var(--status-online)".to_string(), dot: true }
                div { style: "width: 1px; height: 16px; background: var(--border-subtle);" }
                StatusBadge { label: "OFFLINE".to_string(), value: s.offline_clients as usize, color: "var(--status-offline)".to_string(), dot: false }
                div { style: "width: 1px; height: 16px; background: var(--border-subtle);" }
                StatusBadge { label: "PENDING".to_string(), value: s.pending_tasks as usize, color: "var(--severity-medium)".to_string(), dot: false }
            }
        }
    }
}

#[component]
fn StatusBadge(label: String, value: usize, color: String, dot: bool) -> Element {
    let value_str = format!("{:02}", value);
    rsx! {
        div { class: "flex items-center gap-1.5",
            if dot {
                span { class: "status-dot online pulse-dot" }
            }
            span { class: "text-[10px] font-medium tracking-wide", style: "color: var(--text-secondary);",
                "{label}"
            }
            span { class: "font-mono text-xs font-semibold", style: "color: {color};",
                "{value_str}"
            }
        }
    }
}
