use crate::state::AppState;
use crate::db::log_activity;

pub async fn check_window_watcher_rules(state: &AppState, hwid: &str, titles_to_check: Vec<String>) {
    if titles_to_check.is_empty() {
        return;
    }

    // 1. Read-through cache for watcher rules
    let rules = if let Some(cached) = state.window_watcher_rules_cache.get(hwid) {
        cached.clone()
    } else {
        let db_rules: Vec<(i64, String)> = sqlx::query(
            "SELECT id, pattern FROM window_watcher_rules WHERE hwid = ? OR hwid = 'ALL'"
        )
        .bind(hwid)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| {
            use sqlx::Row;
            (row.get::<i64, _>("id"), row.get::<String, _>("pattern"))
        })
        .collect();
        state.window_watcher_rules_cache.insert(hwid.to_string(), db_rules.clone());
        db_rules
    };

    if rules.is_empty() {
        return;
    }

    for win_title in titles_to_check {
        for (_rule_id, pattern) in &rules {
            if win_title.to_lowercase().contains(&pattern.to_lowercase()) {
                let cache_key = (hwid.to_string(), win_title.to_string(), pattern.to_string());
                
                // Check in-memory alert cache first to avoid database queries on every heartbeat
                let mut is_already_logged = false;
                if let Some(last_matched) = state.window_watcher_alerts_cache.get(&cache_key) {
                    if last_matched.elapsed().as_secs() < 300 {
                        is_already_logged = true;
                    }
                }

                if !is_already_logged {
                    // Fallback to database check (e.g. if the C2 server was recently restarted)
                    let already_logged_db: Option<i64> = sqlx::query_scalar(
                        "SELECT id FROM window_watcher_alerts 
                         WHERE hwid = ? AND window_title = ? AND matched_pattern = ? 
                         AND created_at >= datetime('now', '-5 minutes')"
                    )
                    .bind(hwid)
                    .bind(&win_title)
                    .bind(pattern)
                    .fetch_optional(&state.db)
                    .await
                    .unwrap_or_default();

                    if already_logged_db.is_none() {
                        let _ = sqlx::query(
                            "INSERT INTO window_watcher_alerts (hwid, window_title, matched_pattern) VALUES (?, ?, ?)"
                        )
                        .bind(hwid)
                        .bind(&win_title)
                        .bind(pattern)
                        .execute(&state.db)
                        .await;

                        log_activity(
                            &state.db,
                            Some(hwid),
                            &format!("ALERT MATCHED: Client opened window '{}' (Pattern: '{}')", win_title, pattern),
                            None,
                        );
                    }
                    
                    // Cache the match timestamp in memory to bypass DB lookups for the next 5 minutes
                    state.window_watcher_alerts_cache.insert(cache_key, std::time::Instant::now());
                }
            }
        }
    }
}
