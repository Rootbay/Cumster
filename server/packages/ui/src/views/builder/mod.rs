use crate::auth_state::AuthState;
use dioxus::prelude::*;
use lucide_dioxus::{Check, X, Download};
use shared::models::builder::BuildRecord;

// Import our modular subcomponents
mod components;
mod utils;
mod validation;

use components::ValidatedField;
use utils::fmt_size;
use validation::*;

#[component]
pub fn Builder() -> Element {
    let auth = use_context::<AuthState>();

    let mut build_status = use_signal(|| "Ready to build.".to_string());
    let mut is_building = use_signal(|| false);
    let mut build_log = use_signal(String::new);

    // Config
    let mut server_ip = use_signal(|| "127.0.0.1".to_string());
    let mut server_port = use_signal(|| "4433".to_string());
    let server_name = use_signal(|| "cumster.local".to_string());
    let mut sleep_interval = use_signal(|| "10".to_string());
    let jitter_pct = use_signal(|| "20".to_string());
    let mut build_target = use_signal(|| "windows-x64".to_string());

    // PE Metadata
    let mut pe_desc = use_signal(|| "Windows Service Host".to_string());
    let mut pe_product = use_signal(|| "Microsoft Windows".to_string());
    let mut pe_company = use_signal(|| "Microsoft Corporation".to_string());
    let mut pe_version = use_signal(|| "10.0.0.0".to_string());
    let mut pe_icon = use_signal(|| "".to_string());
    let mut pe_metadata_collapsed = use_signal(|| true);

    // Stager Config
    let mut stager_url = use_signal(|| "http://127.0.0.1:8081/api/payload".to_string());
    let mut payload_key = use_signal(|| {
        let u = uuid::Uuid::new_v4().simple().to_string();
        // Replace the last character with 'X' so it is guaranteed to NOT be valid hex.
        // This ensures stager's build.rs treats it as a 32-byte ASCII string rather than 16-byte hex.
        format!("{}X", &u[..31])
    });
    let mut stager_exec = use_signal(|| "memexec".to_string());
    let mut hollow_target = use_signal(|| "C:\\Windows\\System32\\svchost.exe".to_string());
    let mut stager_debug = use_signal(|| false);

    // Build history
    let mut builds = use_signal(Vec::<BuildRecord>::new);
    let mut last_build_filename = use_signal(|| None::<String>);

    // Load stager config from settings + build history
    use_future(move || async move {
        let api_url = AuthState::api_url();
        if let Some(client) = auth.api_client() {
            // Load settings
            if let Ok(resp) = client.get(format!("{}/api/settings", api_url)).send().await {
                if let Ok(map) = resp
                    .json::<std::collections::HashMap<String, String>>()
                    .await
                {
                    if let Some(v) = map.get("stager_url") {
                        stager_url.set(v.clone());
                    }
                    if let Some(v) = map.get("payload_key") {
                        payload_key.set(v.clone());
                    }
                }
            }
            // Load build history
            if let Ok(resp) = client.get(format!("{}/api/builds", api_url)).send().await {
                if let Ok(list) = resp.json::<Vec<BuildRecord>>().await {
                    builds.set(list);
                }
            }
        }
    });

    let mut start_build = move |build_stager_too: bool| {
        if *is_building.read() {
            return;
        }
        is_building.set(true);
        build_log.set(String::new());
        last_build_filename.set(None);
        build_status.set(if build_stager_too {
            "Preparing automated build on server...".into()
        } else {
            "Preparing build on server...".into()
        });

        let ip = server_ip().clone();
        let port_val = server_port().clone();
        let name = server_name().clone();
        let sleep = sleep_interval().clone();
        let jitter = jitter_pct().clone();
        let target = build_target().clone();
        let desc = pe_desc().clone();
        let product = pe_product().clone();
        let company = pe_company().clone();
        let version = pe_version().clone();
        let icon = pe_icon().clone();

        let s_url = stager_url().clone();
        let s_key = if build_stager_too {
            let key = uuid::Uuid::new_v4().simple().to_string();
            payload_key.set(key.clone());
            key
        } else {
            payload_key().clone()
        };
        let s_exec = stager_exec().clone();
        let s_hollow_target = hollow_target().clone();
        let s_debug = stager_debug().clone();

        spawn(async move {
            let client = match auth.api_client() {
                Some(c) => c,
                None => {
                    build_status.set("✗ Error: Not authenticated".into());
                    is_building.set(false);
                    return;
                }
            };

            // If building stager, save stager settings first
            if build_stager_too {
                let mut map = std::collections::HashMap::new();
                map.insert("stager_url".to_string(), s_url.clone());
                map.insert("payload_key".to_string(), s_key.clone());
                let _ = client
                    .put(format!("{}/api/settings", AuthState::api_url()))
                    .json(&map)
                    .send()
                    .await;
                if s_key.len() != 32 {
                    build_status.set(format!(
                        "✗ Payload key must be exactly 32 characters (got {})",
                        s_key.len()
                    ));
                    is_building.set(false);
                    return;
                }
            }

            build_status.set("Triggering build on server backend...".into());

            let resp = client
                .post(format!("{}/api/builds/trigger", AuthState::api_url()))
                .json(&serde_json::json!({
                    "server_ip": ip,
                    "server_port": port_val,
                    "server_name": name,
                    "sleep_interval": sleep,
                    "jitter_pct": jitter,
                    "build_target": target,
                    "pe_desc": desc,
                    "pe_product": product,
                    "pe_company": company,
                    "pe_version": version,
                    "pe_icon": icon,
                    "build_stager_too": build_stager_too,
                    "stager_url": s_url,
                    "payload_key": s_key,
                    "stager_exec": s_exec,
                    "hollow_target": s_hollow_target,
                    "stager_debug": s_debug,
                }))
                .send()
                .await;

            let build_id = match resp {
                Ok(r) => {
                    if r.status().is_success() {
                        if let Ok(json) = r.json::<serde_json::Value>().await {
                            json["build_id"].as_i64()
                        } else {
                            None
                        }
                    } else {
                        let err_text = r.text().await.unwrap_or_default();
                        build_status.set(format!("✗ Trigger build failed: {}", err_text));
                        None
                    }
                }
                Err(e) => {
                    build_status.set(format!("✗ API connection error: {}", e));
                    None
                }
            };

            let build_id = match build_id {
                Some(id) => id,
                None => {
                    is_building.set(false);
                    return;
                }
            };

            // Enter polling loop
            loop {
                crate::sleep(std::time::Duration::from_millis(1500)).await;

                let status_url = format!("{}/api/builds/status/{}", AuthState::api_url(), build_id);
                match client.get(&status_url).send().await {
                    Ok(r) => {
                        if let Ok(json) = r.json::<serde_json::Value>().await {
                            let status = json["status"].as_str().unwrap_or("failed").to_string();
                            let logs = json["build_log"].as_str().unwrap_or("").to_string();
                            let artifact_path = json["artifact_path"].as_str().map(|s| s.to_string());

                            build_log.set(logs);

                            if status == "success" {
                                if let Some(path) = artifact_path {
                                    build_status.set(format!("✓ Build complete — Payload: {}", path));
                                    last_build_filename.set(Some(path));
                                } else {
                                    build_status.set("✓ Build complete".into());
                                }
                                break;
                            } else if status == "failed" {
                                build_status.set("✗ Server build failed. Check logs below.".into());
                                break;
                            } else {
                                build_status.set(format!("Building payload (ID: {})...", build_id));
                            }
                        } else {
                            build_status.set("✗ Error parsing status response".into());
                            break;
                        }
                    }
                    Err(e) => {
                        build_status.set(format!("✗ Error polling build status: {}", e));
                        break;
                    }
                }
            }

            // Refresh build history
            if let Ok(resp) = client.get(format!("{}/api/builds", AuthState::api_url())).send().await {
                if let Ok(list) = resp.json::<Vec<BuildRecord>>().await {
                    builds.set(list);
                }
            }

            is_building.set(false);
        });
    };

    // Active validation states - read signals efficiently without cloning on every keystroke
    let ip_val = server_ip.read();
    let server_ip_err = validate_ip_or_domain(&ip_val);

    let port_val = server_port.read();
    let server_port_err = validate_port(&port_val);

    let name_val = server_name.read();
    let server_name_err = validate_sni(&name_val);

    let sleep_val = sleep_interval.read();
    let sleep_interval_err = validate_sleep(&sleep_val);

    let jitter_val = jitter_pct.read();
    let jitter_pct_err = validate_jitter(&jitter_val);

    let pe_version_val = pe_version.read();
    let pe_version_err = validate_pe_version(&pe_version_val);

    let icon_val = pe_icon.read();
    let pe_icon_err = validate_pe_icon(&icon_val);

    let stager_url_val = stager_url.read();
    let stager_url_err = validate_stager_url(&stager_url_val, true);

    let key_val = payload_key.read();
    let payload_key_err = validate_payload_key(&key_val, true);

    let hollow_val = hollow_target.read();
    let hollow_target_err = validate_hollow_target(&hollow_val, stager_exec.read().as_str() == "hollowing");

    let is_client_valid = server_ip_err.is_none()
        && server_port_err.is_none()
        && server_name_err.is_none()
        && sleep_interval_err.is_none()
        && jitter_pct_err.is_none()
        && pe_version_err.is_none()
        && pe_icon_err.is_none();

    let is_stager_valid = is_client_valid
        && stager_url_err.is_none()
        && payload_key_err.is_none()
        && hollow_target_err.is_none();

    rsx! {
        crate::views::PremiumStyles {}
        div { class: "view-container",
            div { class: "glass-panel", style: "max-width: 1000px;",
                h2 { style: "margin-bottom: 0.25rem;", "Client Builder" }
                p { style: "color: var(--text-muted); margin-bottom: 1.5rem; font-size: 0.9rem;",
                    "Configure and generate client payloads with embedded parameters."
                }

                // ─── Config ───
                div { style: "margin-bottom: 1.5rem;",
                    div { style: "font-size: 0.75rem; color: var(--accent); font-weight: 700; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 0.75rem;",
                        "Connection"
                    }
                    div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 1rem;",
                        {
                            rsx! {
                                ValidatedField {
                                    label: "Server IP".to_string(),
                                    value: server_ip.read().clone(),
                                    disabled: is_building(),
                                    error: server_ip_err,
                                    on_change: move |v| server_ip.set(v),
                                }
                                ValidatedField {
                                    label: "Port".to_string(),
                                    value: server_port.read().clone(),
                                    disabled: is_building(),
                                    error: server_port_err,
                                    on_change: move |v| server_port.set(v),
                                }
                                ValidatedField {
                                    label: "Sleep Interval (sec)".to_string(),
                                    value: sleep_interval.read().clone(),
                                    disabled: is_building(),
                                    error: sleep_interval_err,
                                    on_change: move |v| sleep_interval.set(v),
                                }
                            }
                        }
                        div { style: "display: flex; flex-direction: column; gap: 6px;",
                            label { style: "font-size: 0.8rem; color: var(--text-muted); font-weight: 600; text-transform: uppercase; letter-spacing: 0.5px;",
                                "Build Target"
                            }
                            select {
                                class: "premium-select",
                                value: "{build_target}",
                                disabled: is_building(),
                                onchange: move |e| build_target.set(e.value().clone()),
                                option { value: "windows-x64", "Windows x64" }
                                option { value: "windows-x86", "Windows x86" }
                                option { value: "linux-x64", "Linux x64" }
                            }
                        }
                    }
                }

                // ─── PE Metadata ───
                div { style: "margin-bottom: 1.5rem; border: 1px solid rgba(255,255,255,0.05); border-radius: 10px; background: rgba(255,255,255,0.01); overflow: hidden; transition: all 0.3s ease-in-out;",
                    // Collapsible Header
                    div {
                        style: "display: flex; align-items: center; justify-content: space-between; padding: 12px 16px; cursor: pointer; user-select: none; background: rgba(0,0,0,0.15); transition: background 0.2s;",
                        onclick: move |_| pe_metadata_collapsed.set(!pe_metadata_collapsed()),
                        div { style: "font-size: 0.75rem; color: var(--accent); font-weight: 700; text-transform: uppercase; letter-spacing: 1px; display: flex; align-items: center; gap: 8px;",
                            span { "PE Metadata" }
                            span { style: "font-size: 0.7rem; color: var(--text-muted); font-weight: 400; text-transform: none; letter-spacing: 0;",
                                "(Optional spoofing)"
                            }
                        }
                        {
                            let rotate = if pe_metadata_collapsed() {
                                "rotate(0deg)"
                            } else {
                                "rotate(90deg)"
                            };
                            rsx! {
                                span { style: "color: var(--text-muted); transition: transform 0.2s ease; transform: {rotate}; display: flex; align-items: center;",
                                    lucide_dioxus::ChevronRight { size: 16 }
                                }
                            }
                        }
                    }
                    if !pe_metadata_collapsed() {
                        div { style: "padding: 16px; display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; border-top: 1px solid rgba(255,255,255,0.05);",
                            {
                                rsx! {
                                    ValidatedField {
                                        label: "File Description".to_string(),
                                        value: pe_desc.read().clone(),
                                        disabled: is_building(),
                                        error: None,
                                        on_change: move |v| pe_desc.set(v),
                                    }
                                    ValidatedField {
                                        label: "Product Name".to_string(),
                                        value: pe_product.read().clone(),
                                        disabled: is_building(),
                                        error: None,
                                        on_change: move |v| pe_product.set(v),
                                    }
                                    ValidatedField {
                                        label: "Company Name".to_string(),
                                        value: pe_company.read().clone(),
                                        disabled: is_building(),
                                        error: None,
                                        on_change: move |v| pe_company.set(v),
                                    }
                                    ValidatedField {
                                        label: "File Version".to_string(),
                                        value: pe_version.read().clone(),
                                        disabled: is_building(),
                                        error: pe_version_err,
                                        on_change: move |v| pe_version.set(v),
                                    }
                                }
                            }
                            div { style: "grid-column: 1 / -1;",
                                {
                                    rsx! {
                                        ValidatedField {
                                            label: "Icon Path (.ico)".to_string(),
                                            value: pe_icon.read().clone(),
                                            disabled: is_building(),
                                            error: pe_icon_err,
                                            on_change: move |v| pe_icon.set(v),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // ─── Stager Config ───
                div { style: "margin-bottom: 1.5rem;",
                    div { style: "font-size: 0.75rem; color: var(--accent); font-weight: 700; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 0.75rem;",
                        "Stager Configuration"
                    }
                    div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 1rem;",
                        {
                            rsx! {
                                ValidatedField {
                                    label: "Download URL".to_string(),
                                    value: stager_url.read().clone(),
                                    disabled: is_building(),
                                    error: stager_url_err,
                                    on_change: move |v| stager_url.set(v),
                                }
                            }
                        }
                        // Execution method selector
                        div { style: "display: flex; flex-direction: column; gap: 6px;",
                            label { style: "font-size: 0.8rem; color: var(--text-muted); font-weight: 600; text-transform: uppercase; letter-spacing: 0.5px;",
                                "Execution Method"
                            }
                            select {
                                class: "premium-select",
                                value: "{stager_exec}",
                                disabled: is_building(),
                                onchange: move |e| stager_exec.set(e.value().clone()),
                                option { value: "memexec", "In-Memory (memexec)" }
                                option { value: "hollowing", "Process Hollowing" }
                            }
                        }
                        if stager_exec() == "hollowing" {
                            {
                                rsx! {
                                    ValidatedField {
                                        label: "Hollow Target (e.g. svchost.exe)".to_string(),
                                        value: hollow_target.read().clone(),
                                        disabled: is_building(),
                                        error: hollow_target_err,
                                        on_change: move |v| hollow_target.set(v),
                                    }
                                }
                            }
                        }
                        
                        div { style: "grid-column: 1 / -1; display: flex; align-items: center; gap: 10px; margin-top: 8px;",
                            input {
                                r#type: "checkbox",
                                id: "stager_debug",
                                checked: stager_debug(),
                                disabled: is_building(),
                                onchange: move |e| stager_debug.set(e.checked()),
                            }
                            label {
                                r#for: "stager_debug",
                                style: "font-size: 0.85rem; color: var(--text); user-select: none; cursor: pointer;",
                                "Enable Debug Mode (Shows terminal window and detailed logs when the stager runs)"
                            }
                        }
                    }
                }

                // ─── Build Buttons ───
                div { style: "display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem;",
                    {
                        let is_build_active = *is_building.read();
                        let client_btn_disabled = is_build_active || !is_client_valid;
                        let stager_btn_disabled = is_build_active || !is_stager_valid;

                        rsx! {
                            button {
                                onclick: move |_| start_build(false),
                                disabled: client_btn_disabled,
                                class: "btn-premium-secondary",
                                if *is_building.read() {
                                    "Building..."
                                } else {
                                    "Build Stageless Client"
                                }
                            }
                            button {
                                onclick: move |_| start_build(true),
                                disabled: stager_btn_disabled,
                                class: "btn-premium-primary",
                                if *is_building.read() {
                                    "Building..."
                                } else {
                                    "Build Automated Stager"
                                }
                            }
                            if let Some(filename) = last_build_filename() {
                                button {
                                    onclick: move |_| {
                                        let filename_clone = filename.clone();
                                        spawn(async move {
                                            let url = format!(
                                                "{}/api/builds/download/{}",
                                                AuthState::api_url(),
                                                filename_clone,
                                            );
                                            let _ = document::eval(&format!("window.open('{}', '_blank')", url)).await;
                                        });
                                    },
                                    style: "padding: 12px 20px; background: var(--accent-secondary); color: #fff; border: none; border-radius: 10px; cursor: pointer; font-weight: 600; font-size: 0.95rem; transition: all 0.3s; display: flex; align-items: center; gap: 8px; box-shadow: 0 4px 15px rgba(59, 130, 246, 0.3);",
                                    Download { size: 18 }
                                    "Download Payload"
                                }
                            }
                        }
                    }
                }

                // Status Box
                div { style: "margin-bottom: 1.5rem;",
                    div { style: "color: #e2e8f0; font-family: 'Inter', monospace; background: rgba(0,0,0,0.3); padding: 10px 16px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.05); font-size: 0.85rem; width: 100%;",
                        "{build_status}"
                    }
                }

                // ─── Build Log ───
                if !build_log().is_empty() {
                    div { style: "background: #0d1117; border: 1px solid #30363d; border-radius: 8px; padding: 12px 16px; font-family: 'JetBrains Mono','Fira Code',monospace; font-size: 0.8rem; color: #8b949e; max-height: 250px; overflow-y: auto; white-space: pre-wrap; line-height: 1.5; margin-bottom: 1.5rem;",
                        "{build_log}"
                    }
                }

                // ─── Build History ───
                if !builds().is_empty() {
                    div { style: "margin-top: 1rem;",
                        div { style: "font-size: 0.75rem; color: var(--accent); font-weight: 700; text-transform: uppercase; letter-spacing: 1px; margin-bottom: 0.75rem;",
                            "Build History"
                        }
                        div { style: "background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.05); border-radius: 12px; overflow: hidden;",
                            // Header
                            div { style: "display: grid; grid-template-columns: 50px 1fr 80px 80px 1fr 120px; padding: 8px 16px; border-bottom: 1px solid rgba(255,255,255,0.08); font-size: 0.75rem; color: var(--text-muted); font-weight: 600; text-transform: uppercase; letter-spacing: 0.5px;",
                                div { "#" }
                                div { "Target" }
                                div { "Mode" }
                                div { "Status" }
                                div { "Size" }
                                div { "Date" }
                            }
                            for build in builds().iter() {
                                {
                                    let status_color = if build.status == "success" { "#34d399" } else { "#ef4444" };
                                    let size_str = build
                                        .artifact_size
                                        .map(|s| fmt_size(s as u64))
                                        .unwrap_or_else(|| "—".into());
                                    let date = build.created_at.chars().take(16).collect::<String>();
                                    rsx! {
                                        div { style: "display: grid; grid-template-columns: 50px 1fr 80px 80px 1fr 120px; padding: 6px 16px; border-bottom: 1px solid rgba(255,255,255,0.03); font-size: 0.85rem; color: #e2e8f0; align-items: center;",
                                            div { style: "color: var(--text-muted); font-size: 0.8rem;", "#{build.id}" }
                                            div { "{build.target}" }
                                            div { style: "font-size: 0.8rem;", "{build.mode}" }
                                            div { style: "color: {status_color}; font-weight: 600; font-size: 0.8rem; display: flex; align-items: center;",
                                                if build.status == "success" {
                                                    Check { size: 16 }
                                                } else {
                                                    X { size: 16 }
                                                }
                                            }
                                            div { style: "color: var(--text-muted); font-size: 0.8rem;", "{size_str}" }
                                            div { style: "color: var(--text-muted); font-size: 0.75rem;", "{date}" }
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
