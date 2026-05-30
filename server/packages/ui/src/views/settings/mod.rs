use crate::auth_state::AuthState;
use dioxus::prelude::*;
use shared::models::auth::SettingsMap;
use lucide_dioxus::{CircleCheck, CircleX};
use crate::views::PremiumStyles;

mod appearance;
mod network;
mod security;

pub use appearance::AppearanceCard;
pub use network::NetworkCard;
pub use security::SecurityCard;

pub const SETTINGS_CSS: Asset = asset!("/assets/settings.css");

#[component]
pub fn BuilderCard(
    default_port: Signal<String>,
    default_target_os: Signal<String>,
    build_output_folder: Signal<String>,
    on_save: EventHandler<(String, String)>,
) -> Element {
    rsx! {
        div { class: "max-w-[512px] flex flex-col gap-5",
            
            h3 { class: "text-[11px] font-semibold tracking-widest text-[var(--text-secondary)] uppercase m-0",
                "Builder Defaults"
            }
            
            div { class: "flex flex-col gap-4",
                
                // Default Port
                div { class: "flex flex-col gap-1",
                    label { class: "text-[10px] uppercase tracking-wide block text-[var(--text-secondary)]",
                        "Default Port"
                    }
                    input {
                        r#type: "number",
                        value: "{default_port}",
                        oninput: move |e| {
                            let mut default_port = default_port;
                            default_port.set(e.value());
                        },
                        onchange: move |e| {
                            on_save.call(("default_port".into(), e.value()));
                        },
                        class: "w-full px-2 py-1.5 rounded text-[11px] font-mono bg-[var(--surface-solid)] border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none transition-all focus:border-[var(--accent)] focus:shadow-[0_0_8px_var(--accent-glow)]",
                    }
                }
                
                // Default Target OS
                div { class: "flex flex-col gap-1",
                    label { class: "text-[10px] uppercase tracking-wide block text-[var(--text-secondary)]",
                        "Default Target OS"
                    }
                    select {
                        value: "{default_target_os}",
                        onchange: move |e| {
                            let mut default_target_os = default_target_os;
                            default_target_os.set(e.value());
                            on_save.call(("default_target_os".into(), e.value()));
                        },
                        class: "w-full px-2 py-1.5 rounded text-[11px] bg-[var(--surface-solid)] border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none focus:border-[var(--accent)]",
                        option { "Windows" }
                        option { "Linux" }
                        option { "macOS" }
                    }
                }
                
                // Build Output Folder
                div { class: "flex flex-col gap-1",
                    label { class: "text-[10px] uppercase tracking-wide block text-[var(--text-secondary)]",
                        "Build Output Folder"
                    }
                    input {
                        r#type: "text",
                        value: "{build_output_folder}",
                        oninput: move |e| {
                            let mut build_output_folder = build_output_folder;
                            build_output_folder.set(e.value());
                        },
                        onchange: move |e| {
                            on_save.call(("build_output_folder".into(), e.value()));
                        },
                        class: "w-full px-2 py-1.5 rounded text-[11px] font-mono bg-[var(--surface-solid)] border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none transition-all focus:border-[var(--accent)] focus:shadow-[0_0_8px_var(--accent-glow)]",
                    }
                }
            }
        }
    }
}

#[component]
pub fn Settings() -> Element {
    let auth = use_context::<AuthState>();

    // Settings signals
    let mut theme = use_signal(|| "midnight".to_string());
    let mut animations = use_signal(|| true);
    let mut compact_mode = use_signal(|| false);
    
    let mut port = use_signal(|| "4433".to_string());
    let mut ws_enabled = use_signal(|| true);
    let mut ws_port = use_signal(|| "8443".to_string());
    
    let mut two_factor = use_signal(|| false);
    let mut notifications = use_signal(|| true);
    let mut session_timeout = use_signal(|| "30".to_string());
    
    let mut default_port = use_signal(|| "4433".to_string());
    let mut default_target_os = use_signal(|| "Windows".to_string());
    let mut build_output_folder = use_signal(|| "/builds/".to_string());

    let mut loaded = use_signal(|| false);
    let mut saving = use_signal(|| false);
    let mut toast_msg = use_signal(|| None::<(String, bool)>); // (message, is_success)

    // Load settings from API on mount
    use_future(move || async move {
        let api_url = AuthState::api_url();
        if let Some(client) = auth.api_client() {
            if let Ok(resp) = client.get(format!("{}/api/settings", api_url)).send().await {
                if let Ok(map) = resp.json::<SettingsMap>().await {
                    if let Some(v) = map.get("theme") {
                        theme.set(v.clone());
                    }
                    if let Some(v) = map.get("animations") {
                        animations.set(v == "true");
                    }
                    if let Some(v) = map.get("compact_mode") {
                        compact_mode.set(v == "true");
                    }
                    if let Some(v) = map.get("quic_port") {
                        port.set(v.clone());
                    }
                    if let Some(v) = map.get("ws_enabled") {
                        ws_enabled.set(v == "true");
                    }
                    if let Some(v) = map.get("ws_port") {
                        ws_port.set(v.clone());
                    }
                    if let Some(v) = map.get("two_factor") {
                        two_factor.set(v == "true");
                    }
                    if let Some(v) = map.get("notifications") {
                        notifications.set(v == "true");
                    }
                    if let Some(v) = map.get("session_timeout") {
                        session_timeout.set(v.clone());
                    }
                    if let Some(v) = map.get("default_port") {
                        default_port.set(v.clone());
                    }
                    if let Some(v) = map.get("default_target_os") {
                        default_target_os.set(v.clone());
                    }
                    if let Some(v) = map.get("build_output_folder") {
                        build_output_folder.set(v.clone());
                    }
                    loaded.set(true);
                }
            }
        }
    });

    // Save a single setting
    let mut save_setting = move |key: String, value: String| {
        saving.set(true);
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                let mut map = SettingsMap::new();
                map.insert(key.clone(), value);
                match client
                    .put(format!("{}/api/settings", api_url))
                    .json(&map)
                    .send()
                    .await
                {
                    Ok(resp) if resp.status().is_success() => {
                        toast_msg.set(Some((format!("{} updated", key), true)));
                    }
                    _ => {
                        toast_msg.set(Some(("Failed to save".into(), false)));
                    }
                }
            }
            saving.set(false);

            // Auto-dismiss toast after 2s
            crate::sleep(std::time::Duration::from_secs(2)).await;
            toast_msg.set(None);
        });
    };

    // Apply theme to body
    use_effect(move || {
        let t = theme();
        spawn(async move {
            let js = format!(r#"document.body.setAttribute("data-theme", "{}");"#, t);
            let _ = dioxus::prelude::document::eval(&js);
        });
    });

    let auth_restart = auth;
    let restart_listener = move || {
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth_restart.api_client() {
                let _ = client
                    .post(format!("{}/api/settings/restart-listener", api_url))
                    .send()
                    .await;
            }
        });
    };

    let set_toast_error = move |msg: String| {
        toast_msg.set(Some((msg, false)));
        spawn(async move {
            crate::sleep(std::time::Duration::from_secs(2)).await;
            toast_msg.set(None);
        });
    };

    let mut active_tab = use_signal(|| "general".to_string());

    rsx! {
        PremiumStyles {}
        document::Link { rel: "stylesheet", href: SETTINGS_CSS }
        
        div { class: "flex flex-col h-full w-full font-sans box-border",
            
            // Toolbar
            div { class: "flex items-center px-3 py-2.5 border-b border-[var(--border-subtle)] bg-[var(--surface-glass)] backdrop-blur-md z-10",
                lucide_dioxus::Settings { size: 13, class: "text-[var(--accent)] mr-2" }
                span { class: "text-xs font-medium text-[var(--text-primary)]",
                    "Settings"
                }
            }
            
            div { class: "flex-1 flex flex-row overflow-hidden w-full h-full",
                
                // Left Settings Sidebar
                div { class: "w-[180px] py-2 border-r border-[var(--border-subtle)] bg-[var(--surface-glass)] flex flex-col flex-shrink-0 overflow-y-auto",
                    
                    for (id, label) in [
                        ("general", "General"),
                        ("network", "Network"),
                        ("security", "Security"),
                        ("builder", "Builder"),
                        ("history", "History")
                    ] {
                        {
                            let is_active = active_tab() == id;
                            let bg = if is_active { "bg-[var(--accent-dim)]" } else { "bg-transparent" };
                            let color = if is_active { "text-[var(--accent)]" } else { "text-[var(--text-primary)]" };
                            let border_style = if is_active { "border-l-2 border-[var(--accent)]" } else { "border-l-2 border-transparent" };
                            
                            rsx! {
                                button {
                                    key: "{id}",
                                    onclick: move |_| active_tab.set(id.to_string()),
                                    class: "w-full flex items-center gap-2.5 px-4 py-2 border-none cursor-pointer text-left text-xs font-medium transition-all {bg} {color} hover:bg-[var(--surface-hover)] outline-none {border_style}",
                                    
                                    match id {
                                        "general" => rsx! { lucide_dioxus::Palette { size: 14 } },
                                        "network" => rsx! { lucide_dioxus::Globe { size: 14 } },
                                        "security" => rsx! { lucide_dioxus::Shield { size: 14 } },
                                        "builder" => rsx! { lucide_dioxus::Wrench { size: 14 } },
                                        _ => rsx! { lucide_dioxus::History { size: 14 } }
                                    }
                                    
                                    span { "{label}" }
                                }
                            }
                        }
                    }
                }
                
                // Right Settings Content
                div { class: "flex-1 p-5 overflow-y-auto box-border bg-transparent",
                    
                    if !loaded() {
                        div { class: "p-12 text-center text-[var(--text-secondary)] text-[13px]",
                            "Loading configuration parameters..."
                        }
                    } else {
                        match active_tab().as_str() {
                            "general" => rsx! {
                                AppearanceCard {
                                    theme,
                                    animations,
                                    compact_mode,
                                    on_save: move |(k, v)| save_setting(k, v),
                                }
                            },
                            "network" => rsx! {
                                NetworkCard {
                                    port,
                                    ws_enabled,
                                    ws_port,
                                    saving: saving(),
                                    on_save: move |(k, v)| save_setting(k, v),
                                    on_restart: move |_| restart_listener(),
                                    on_error: set_toast_error,
                                }
                            },
                            "security" => rsx! {
                                SecurityCard {
                                    two_factor,
                                    notifications,
                                    session_timeout,
                                    on_save: move |(k, v)| save_setting(k, v),
                                }
                            },
                            "builder" => rsx! {
                                BuilderCard {
                                    default_port,
                                    default_target_os,
                                    build_output_folder,
                                    on_save: move |(k, v)| save_setting(k, v),
                                }
                            },
                            // History/Logs card
                            _ => rsx! {
                                div { class: "max-w-[600px] flex flex-col gap-3",
                                    h3 { class: "text-[11px] font-semibold tracking-widest text-[var(--text-secondary)] uppercase mt-0 mb-2",
                                        "Connection Logs"
                                    }
                                    div { class: "flex flex-col gap-[1px] border border-[var(--border-subtle)] rounded-md overflow-hidden bg-black/10",
                                        for log in [
                                            ("2024-01-15 09:32:14", "Build #142 completed", "build", "var(--accent)"),
                                            ("2024-01-15 09:28:45", "Client DESKTOP-ADMIN01 connected", "connect", "var(--status-online)"),
                                            ("2024-01-15 09:25:01", "Shell session opened on SERVER-DC01", "action", "var(--severity-medium)"),
                                            ("2024-01-15 09:20:33", "LAPTOP-DEV03 registered (new client)", "connect", "var(--status-online)"),
                                            ("2024-01-15 09:15:18", "Build #141 started", "build", "var(--accent)"),
                                            ("2024-01-15 09:10:52", "User login from 192.168.1.45", "auth", "var(--text-primary)"),
                                            ("2024-01-15 08:58:22", "UBUNTU-DEV disconnected (timeout)", "disconnect", "var(--status-offline)"),
                                            ("2024-01-15 08:45:10", "Settings updated: listener port", "config", "var(--text-secondary)"),
                                        ] {
                                            div {
                                                key: "{log.1}",
                                                class: "flex items-center gap-3 px-3 py-2.5 border-b border-[var(--border-subtle)] font-mono text-[11px] bg-[var(--surface-solid)]",
                                                span { class: "text-[var(--text-secondary)] flex-shrink-0 w-[120px]", "{log.0}" }
                                                span {
                                                    style: format!(
                                                        "font-size: 9px; font-weight: 600; padding: 1px 4px; border-radius: 2px; background: {}15; color: {}; flex-shrink: 0;",
                                                        log.3, log.3
                                                    ),
                                                    "{log.2}"
                                                }
                                                span { class: "text-[var(--text-primary)]", "{log.1}" }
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

        // Toast notification
        if let Some((msg, is_ok)) = toast_msg() {
            div { class: if is_ok { "settings-toast settings-toast-success" } else { "settings-toast settings-toast-error" },
                if is_ok {
                    CircleCheck { size: 18 }
                } else {
                    CircleX { size: 18 }
                }
                span { "{msg}" }
            }
        }
    }
}
