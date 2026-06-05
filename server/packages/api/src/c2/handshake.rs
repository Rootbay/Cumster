use crate::state::AppState;
use crate::db::log_activity;
use crate::c2::watcher::check_window_watcher_rules;
use anyhow::Result;
use shared::models::client::{ClientInfo, ClientHandshake};

pub async fn perform_handshake(connection: &quinn::Connection, state: &AppState) -> Result<String> {
    // 1. Wait for the client to send its ClientHandshake payload
    let mut recv = connection.accept_uni().await?;
    let buf = shared::protocol::framing::read_frame_required(&mut recv).await?;

    let handshake: ClientHandshake = match bincode::deserialize(&buf) {
        Ok(hs) => hs,
        Err(_) => anyhow::bail!("Failed to parse ClientHandshake"),
    };

    let hwid = match handshake {
        ClientHandshake::Full(mut client_info) => {
            let ip = connection.remote_address().ip().to_string();
            client_info.ip_address = Some(ip.clone());
            client_info.ping = Some(connection.rtt().as_millis() as u64);
            let hwid = client_info.hwid.clone();

            // Fetch existing client info to preserve group and check if we need a new IP lookup
            let existing_json: Option<String> = sqlx::query_scalar("SELECT info_json FROM clients WHERE hwid = ?")
                .bind(&hwid)
                .fetch_optional(&state.db)
                .await?;

            let mut needs_lookup = true;
            if let Some(json_str) = existing_json {
                if let Ok(old_info) = serde_json::from_str::<ClientInfo>(&json_str) {
                    if let Some(ref old_group) = old_info.group {
                        client_info.group = Some(old_group.clone());
                    }
                    if old_info.ip_address.as_deref() == Some(&ip) {
                        needs_lookup = false;
                        client_info.geo_location = old_info.geo_location;
                        if client_info.country_code.is_none() {
                            client_info.country_code = old_info.country_code;
                        }
                        client_info.isp = old_info.isp;
                        client_info.timezone = old_info.timezone;
                    }
                }
            }

            if needs_lookup {
                if let Ok(ip_addr) = ip.parse::<std::net::IpAddr>() {
                    // Offline City Lookup
                    if let Some(city_db) = state.geoip_city.as_ref() {
                        if let Ok(city) = city_db.lookup::<maxminddb::geoip2::City>(ip_addr) {
                            let mut loc = String::new();
                            if let Some(country) = city.country.as_ref().and_then(|c| c.names.as_ref()).and_then(|n| n.get(&"en")) {
                                loc = country.to_string();
                                client_info.country_code = city.country.as_ref().and_then(|c| c.iso_code).map(|s| s.to_string());
                            }
                            if let Some(city_name) = city.city.as_ref().and_then(|c| c.names.as_ref()).and_then(|n| n.get(&"en")) {
                                if !loc.is_empty() {
                                    loc = format!("{}, {}", city_name, loc);
                                } else {
                                    loc = city_name.to_string();
                                }
                            }
                            if !loc.is_empty() {
                                client_info.geo_location = Some(loc);
                            }
                            if let Some(location) = city.location.as_ref() {
                                if let Some(tz) = location.time_zone {
                                    client_info.timezone = Some(tz.to_string());
                                }
                            }
                        }
                    }

                    // Offline ASN Lookup
                    if let Some(asn_db) = state.geoip_asn.as_ref() {
                        if let Ok(asn) = asn_db.lookup::<maxminddb::geoip2::Asn>(ip_addr) {
                            if let Some(org) = asn.autonomous_system_organization {
                                client_info.isp = Some(org.to_string());
                            }
                        }
                    }
                }
            }

            // Fallback for geo_location if Geo-IP lookup failed (e.g. for localhost/local IPs)
            if client_info.geo_location.is_none() || client_info.geo_location.as_deref() == Some("Unknown") {
                if let Some(ref cc) = client_info.country_code {
                    let country_name = match cc.to_uppercase().as_str() {
                        "SE" => "Sweden",
                        "US" => "United States",
                        "NO" => "Norway",
                        "DK" => "Denmark",
                        "FI" => "Finland",
                        "DE" => "Germany",
                        "FR" => "France",
                        "GB" => "United Kingdom",
                        "CA" => "Canada",
                        "AU" => "Australia",
                        "NL" => "Netherlands",
                        "ES" => "Spain",
                        "IT" => "Italy",
                        "RU" => "Russia",
                        "JP" => "Japan",
                        "CN" => "China",
                        "IN" => "India",
                        "BR" => "Brazil",
                        _ => cc.as_str(),
                    };
                    client_info.geo_location = Some(country_name.to_string());
                }
            }

            tracing::debug!(
                "Client Authenticated (Full Beacon)! HWID: {} | IP: {} | OS: {}",
                hwid,
                ip,
                client_info.os_version
            );
            log_activity(&state.db, Some(&hwid), "Client full beacon", None);

            // Add or update global state in DB immediately with what we have
            let info_json = serde_json::to_string(&client_info)?;
            sqlx::query(
                "INSERT INTO clients (hwid, info_json, last_seen) VALUES (?, ?, CURRENT_TIMESTAMP)
                 ON CONFLICT(hwid) DO UPDATE SET info_json = excluded.info_json, last_seen = CURRENT_TIMESTAMP"
            )
            .bind(&hwid)
            .bind(&info_json)
            .execute(&state.db)
            .await?;

            let _ = sqlx::query(
                "INSERT INTO hwid_usernames (hwid, username) VALUES (?, ?)
                 ON CONFLICT(hwid) DO UPDATE SET username = excluded.username"
            )
            .bind(&hwid)
            .bind(&client_info.username)
            .execute(&state.db)
            .await;

            state.active_clients.insert(hwid.clone(), std::time::Instant::now());

            // Window Watcher Alert Matching Engine
            let mut titles_to_check = Vec::new();
            if let Some(ref current_win) = client_info.active_window {
                titles_to_check.push(current_win.clone());
            }
            if let Some(ref recents) = client_info.recent_windows {
                for w in recents {
                    if !titles_to_check.contains(w) {
                        titles_to_check.push(w.clone());
                    }
                }
            }
            check_window_watcher_rules(state, &hwid, titles_to_check).await;

            hwid
        },
        ClientHandshake::Heartbeat(hb) => {
            let hwid = hb.hwid.clone();
            
            // Check if known
            if !state.active_clients.contains_key(&hwid) {
                let exists: Option<i64> = sqlx::query_scalar("SELECT 1 FROM clients WHERE hwid = ?")
                    .bind(&hwid)
                    .fetch_optional(&state.db)
                    .await?;
                if exists.is_none() {
                    // Force the client to drop connection so it retries with a Full beacon next time.
                    connection.close(1u32.into(), b"re-enroll");
                    anyhow::bail!("Client {} needs re-enrollment, rejecting heartbeat", hwid);
                }
            }

            state.active_clients.insert(hwid.clone(), std::time::Instant::now());

            // Merge live heartbeat data (CPU, RAM, active window) into the stored info_json
            // so the UI always shows fresh values instead of stale data from the first beacon.
            let ping = connection.rtt().as_millis() as u64;
            let db_clone = state.db.clone();
            let hwid_db = hwid.clone();
            // Clone recent_windows before spawn takes ownership of hb
            let recent_windows_for_watcher = hb.recent_windows.clone();
            tokio::spawn(async move {
                let existing: Option<String> = sqlx::query_scalar("SELECT info_json FROM clients WHERE hwid = ?")
                    .bind(&hwid_db)
                    .fetch_optional(&db_clone)
                    .await
                    .unwrap_or(None);

                if let Some(json_str) = existing {
                    if let Ok(mut info) = serde_json::from_str::<ClientInfo>(&json_str) {
                        info.cpu_usage = hb.cpu_usage;
                        info.ram_usage = hb.ram_usage;
                        info.active_window = hb.active_window;
                        info.ping = Some(ping);
                        if let Some(ref recents) = hb.recent_windows {
                            if let Some(ref mut existing_recents) = info.recent_windows {
                                for w in recents {
                                    if !existing_recents.contains(w) {
                                        existing_recents.push(w.clone());
                                    }
                                }
                                // Cap at 100 entries
                                if existing_recents.len() > 100 {
                                    *existing_recents = existing_recents.split_off(existing_recents.len() - 100);
                                }
                            } else {
                                info.recent_windows = Some(recents.clone());
                            }
                        }

                        if let Ok(updated_json) = serde_json::to_string(&info) {
                            let _ = sqlx::query("UPDATE clients SET info_json = ?, last_seen = CURRENT_TIMESTAMP WHERE hwid = ?")
                                .bind(&updated_json)
                                .bind(&hwid_db)
                                .execute(&db_clone)
                                .await;
                        }
                    }
                } else {
                    // Fallback: just update last_seen if info_json doesn't exist
                    let _ = sqlx::query("UPDATE clients SET last_seen = CURRENT_TIMESTAMP WHERE hwid = ?")
                        .bind(&hwid_db)
                        .execute(&db_clone)
                        .await;
                }
            });

            // Only check newly observed windows during heartbeats to avoid spamming the database
            let mut titles_to_check = Vec::new();
            if let Some(ref recents) = recent_windows_for_watcher {
                for w in recents {
                    if !titles_to_check.contains(w) {
                        titles_to_check.push(w.clone());
                    }
                }
            }
            if !titles_to_check.is_empty() {
                check_window_watcher_rules(state, &hwid, titles_to_check).await;
            }
            hwid
        }
    };

    Ok(hwid)
}
