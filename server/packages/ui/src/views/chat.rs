use crate::auth_state::AuthState;
use dioxus::prelude::*;
use lucide_dioxus::{MessageSquare, Send, User, Terminal, Info, Shield, Cpu, HardDrive, Globe, RefreshCw, X};
use shared::models::chat::ChatMessage;
use shared::models::client::ClientInfo;

#[derive(Clone, Props, PartialEq)]
pub struct ChatProps {
    pub hwid: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ConnectionState {
    Connecting,
    Connected,
    Disconnected,
    Error,
}

#[component]
pub fn Chat(props: ChatProps) -> Element {
    let auth = use_context::<AuthState>();
    let mut messages = use_signal(Vec::<ChatMessage>::new);
    let mut conn_state = use_signal(|| ConnectionState::Connecting);
    let mut error_message = use_signal(String::new);
    let mut input_text = use_signal(String::new);
    let mut reconnect_trigger = use_signal(|| 0);
    
    // UI Drawer state
    let mut show_sidebar = use_signal(|| true);
    let mut client_info = use_signal(|| None::<ClientInfo>);

    let ws_hwid_future = props.hwid.clone();
    let ws_hwid_effect = props.hwid.clone();
    let ws_auth_future = auth.clone();
    let ws_auth_effect = auth.clone();
    
    // Fetch Client Details periodically / on load
    use_future(move || {
        let hwid = ws_hwid_future.clone();
        let ws_auth = ws_auth_future.clone();
        async move {
            let api_url = AuthState::api_url();
            if let Some(client) = ws_auth.api_client() {
                if let Ok(resp) = client.get(format!("{}/api/clients", api_url)).send().await {
                    if let Ok(list) = resp.json::<Vec<ClientInfo>>().await {
                        if let Some(info) = list.into_iter().find(|c| c.hwid == hwid) {
                            client_info.set(Some(info));
                        }
                    }
                }
            }
        }
    });

    // WebSocket lifecycle connected to the reconnect trigger
    use_effect(move || {
        reconnect_trigger(); // Dependency tracking
        conn_state.set(ConnectionState::Connecting);
        
        let api_url = AuthState::api_url();
        let ws_url = api_url.replace("http://", "ws://").replace("https://", "wss://");
        let token = ws_auth_effect.token.read().clone().unwrap_or_default();
        let hwid_url = format!("{ws_url}/api/clients/{ws_hwid_effect}/chat/ws?token={token}");

        let js_code = format!(
            r#"
            console.log("[Chat] Connecting to WS:", "{hwid_url}");
            
            let ws;
            try {{
                ws = new WebSocket("{hwid_url}");
            }} catch (e) {{
                console.error("[Chat] WS creation failed:", e);
                dioxus.send(JSON.stringify({{ type: "error", message: e.message || "Failed to create socket" }}));
                return;
            }}
            
            ws.onopen = () => {{
                console.log("[Chat] WS connected");
                dioxus.send(JSON.stringify({{ type: "connected" }}));
            }};
            
            ws.onmessage = (event) => {{
                dioxus.send(event.data);
            }};
            
            ws.onclose = (event) => {{
                console.log("[Chat] WS closed", event.code, event.reason);
                dioxus.send(JSON.stringify({{ type: "disconnected" }}));
            }};
            
            ws.onerror = (err) => {{
                console.error("[Chat] WS error:", err);
                dioxus.send(JSON.stringify({{ type: "error", message: "Connection error" }}));
            }};
            
            window.__chatSend = (text) => {{
                if (ws && ws.readyState === WebSocket.OPEN) {{
                    ws.send(JSON.stringify({{ text: text }}));
                }}
            }};
            
            window.__chatCleanup = () => {{
                if (ws) ws.close();
                window.__chatSend = null;
                window.__chatCleanup = null;
            }};
            "#
        );

        let mut ev = dioxus::prelude::document::eval(&js_code);

        spawn(async move {
            while let Ok(msg_val) = ev.recv::<serde_json::Value>().await {
                if let Some(msg_str) = msg_val.as_str() {
                    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(msg_str) {
                        if let Some(msg_type) = parsed.get("type") {
                            match msg_type.as_str() {
                                Some("connected") => {
                                    conn_state.set(ConnectionState::Connected);
                                }
                                Some("disconnected") => {
                                    conn_state.set(ConnectionState::Disconnected);
                                }
                                Some("error") => {
                                    let err_msg = parsed.get("message").and_then(|v| v.as_str()).unwrap_or("Error");
                                    error_message.set(err_msg.to_string());
                                    conn_state.set(ConnectionState::Error);
                                }
                                _ => {}
                            }
                        } else if let Ok(chat_msg) = serde_json::from_str::<ChatMessage>(msg_str) {
                            messages.with_mut(|m| m.push(chat_msg));
                        }
                    }
                }
            }
        });
    });

    use_drop(move || {
        let _ = dioxus::prelude::document::eval("if (window.__chatCleanup) window.__chatCleanup();");
    });

    let mut send_message = move || {
        let text = input_text().trim().to_string();
        if text.is_empty() || conn_state() != ConnectionState::Connected {
            return;
        }

        let js = format!("if (window.__chatSend) window.__chatSend({:?});", text);
        let _ = dioxus::prelude::document::eval(&js);
        input_text.set(String::new());
    };

    let handle_keydown = move |e: Event<KeyboardData>| {
        // Submit on Enter, insert newline on Shift+Enter
        if e.key() == Key::Enter && !e.modifiers().shift() {
            e.prevent_default();
            send_message();
        }
    };

    // Smooth viewport auto-scroll
    use_effect(move || {
        let _msgs = messages(); 
        let _ = dioxus::prelude::document::eval("
            setTimeout(() => {
                const el = document.getElementById('chat-viewport');
                if (el) el.scrollTo({ top: el.scrollHeight, behavior: 'smooth' });
            }, 50);
        ");
    });

    let format_time = |timestamp_ms: u64| -> String {
        if timestamp_ms == 0 {
            return String::new();
        }
        let dt = chrono::DateTime::from_timestamp((timestamp_ms / 1000) as i64, ((timestamp_ms % 1000) * 1_000_000) as u32);
        if let Some(d) = dt {
            let local: chrono::DateTime<chrono::Local> = d.into();
            local.format("%H:%M:%S").to_string()
        } else {
            String::new()
        }
    };

    let formatted_uptime = |secs: u64| -> String {
        let days = secs / 86400;
        let hours = (secs % 86400) / 3600;
        let minutes = (secs % 3600) / 60;
        if days > 0 {
            format!("{}d {}h {}m", days, hours, minutes)
        } else if hours > 0 {
            format!("{}h {}m", hours, minutes)
        } else {
            format!("{}m", minutes)
        }
    };

    rsx! {
        div {
            style: "display: flex; height: 100vh; width: 100vw; background: #0b0c10; font-family: 'Inter', -apple-system, sans-serif; overflow: hidden; color: #f1f5f9; box-sizing: border-box;",
            
            // Style Injector for Custom Keyframes & Overrides
            style {
                r#"
                @keyframes premium-spin {{
                    0% {{ transform: rotate(0deg); }}
                    100% {{ transform: rotate(360deg); }}
                }}
                @keyframes premium-fade {{
                    0%, 100% {{ opacity: 0.4; }}
                    50% {{ opacity: 0.95; }}
                }}
                @keyframes pulse {{
                    0%, 100% {{ opacity: 1; transform: scale(1); }}
                    50% {{ opacity: 0.6; transform: scale(1.15); }}
                }}
                @keyframes slideIn {{
                    from {{ transform: translateX(100%); opacity: 0.9; }}
                    to {{ transform: translateX(0); opacity: 1; }}
                }}
                .chat-scrollbar::-webkit-scrollbar {{
                    width: 6px;
                }}
                .chat-scrollbar::-webkit-scrollbar-track {{
                    background: transparent;
                }}
                .chat-scrollbar::-webkit-scrollbar-thumb {{
                    background: rgba(255, 255, 255, 0.08);
                    border-radius: 9999px;
                }}
                .chat-scrollbar {{
                    scrollbar-width: thin;
                    scrollbar-color: rgba(255,255,255,0.08) transparent;
                }}
                .sidebar-slide {{
                    animation: slideIn 0.25s cubic-bezier(0.16, 1, 0.3, 1) forwards;
                }}
                .textarea-focus:focus {{
                    border-color: rgba(99, 102, 241, 0.4) !important;
                    background: rgba(255, 255, 255, 0.04) !important;
                    box-shadow: 0 0 16px rgba(99, 102, 241, 0.05);
                }}
                "#
            }

            // MAIN CHAT INTERFACE AREA
            div {
                style: "flex: 1; display: flex; flex-direction: column; height: 100%; border-right: 1px solid rgba(255, 255, 255, 0.05); position: relative; min-width: 0;",
                
                // HEADER
                div {
                    style: "display: flex; align-items: center; justify-content: space-between; padding: 1rem 1.5rem; background: rgba(15, 17, 23, 0.85); border-bottom: 1px solid rgba(255, 255, 255, 0.05); backdrop-filter: blur(16px); z-index: 10;",
                    
                    div { style: "display: flex; align-items: center; gap: 14px;",
                        div {
                            style: "background: linear-gradient(135deg, rgba(99, 102, 241, 0.15) 0%, rgba(124, 58, 237, 0.15) 100%); border: 1px solid rgba(99, 102, 241, 0.25); border-radius: 12px; width: 44px; height: 44px; display: flex; align-items: center; justify-content: center; color: #818cf8; box-shadow: 0 4px 12px rgba(99, 102, 241, 0.1);",
                            MessageSquare { size: 22 }
                        }
                        div {
                            h2 { style: "margin: 0; font-size: 1.15rem; font-weight: 700; color: #f8fafc; letter-spacing: -0.02em; display: flex; align-items: center; gap: 8px;", 
                                "Client Chat"
                                if let Some(ref info) = *client_info.read() {
                                    span { style: "font-size: 0.8rem; font-weight: 500; padding: 0.15rem 0.5rem; border-radius: 6px; background: rgba(255,255,255,0.06); color: #94a3b8; font-family: monospace;", "{info.hostname}" }
                                }
                            }
                            p { style: "margin: 3px 0 0 0; font-size: 0.72rem; color: #64748b; font-family: monospace; letter-spacing: 0.05em;", "HWID: {props.hwid}" }
                        }
                    }
                    
                    // Header Actions & Badges
                    div { style: "display: flex; align-items: center; gap: 12px;",
                        
                        // Connection Badge
                        div {
                            style: "display: flex; align-items: center; gap: 8px; padding: 0.5rem 1.1rem; border-radius: 9999px; background: rgba(10, 11, 15, 0.6); border: 1px solid rgba(255, 255, 255, 0.05); font-size: 0.78rem; font-weight: 600;",
                            div {
                                style: format!("width: 8px; height: 8px; border-radius: 50%; {}",
                                    match conn_state() {
                                        ConnectionState::Connected => "background: #10b981; box-shadow: 0 0 10px #10b981; animation: pulse 2s infinite;",
                                        ConnectionState::Connecting => "background: #f59e0b; box-shadow: 0 0 10px #f59e0b; animation: pulse 1s infinite;",
                                        ConnectionState::Disconnected => "background: #64748b; box-shadow: 0 0 6px #64748b;",
                                        ConnectionState::Error => "background: #ef4444; box-shadow: 0 0 10px #ef4444;"
                                    }
                                )
                            }
                            span { style: "color: #e2e8f0; font-family: sans-serif;",
                                match conn_state() {
                                    ConnectionState::Connected => "Connected",
                                    ConnectionState::Connecting => "Connecting...",
                                    ConnectionState::Disconnected => "Disconnected",
                                    ConnectionState::Error => "Connection Error",
                                }
                            }
                        }

                        // Reconnect Button (only visible if not connected)
                        if conn_state() != ConnectionState::Connected {
                            button {
                                style: "background: rgba(99, 102, 241, 0.1); border: 1px solid rgba(99, 102, 241, 0.2); color: #818cf8; border-radius: 8px; padding: 0.5rem 0.8rem; font-size: 0.78rem; display: flex; align-items: center; gap: 6px; cursor: pointer; font-weight: 600; transition: all 0.2s;",
                                onclick: move |_| reconnect_trigger.with_mut(|t| *t += 1),
                                RefreshCw { size: 13 }
                                "Retry"
                            }
                        }

                        // Sidebar Toggle
                        button {
                            style: format!("background: rgba(255, 255, 255, 0.04); border: 1px solid rgba(255, 255, 255, 0.06); color: {}; border-radius: 8px; padding: 0.5rem; cursor: pointer; display: flex; align-items: center; justify-content: center; transition: all 0.2s;",
                                if show_sidebar() { "#818cf8" } else { "#94a3b8" }
                            ),
                            onclick: move |_| show_sidebar.set(!show_sidebar()),
                            title: "Toggle client info panel",
                            Info { size: 16 }
                        }
                    }
                }
                
                // MESSAGES VIEWPORT
                div {
                    id: "chat-viewport",
                    class: "chat-scrollbar",
                    style: "flex: 1; padding: 1.75rem; overflow-y: auto; display: flex; flex-direction: column; gap: 1.1rem; scroll-behavior: smooth; background-image: radial-gradient(at 50% 50%, rgba(99, 102, 241, 0.02) 0px, transparent 80%);",
                    
                    if messages.read().is_empty() {
                        div {
                            style: "flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; color: #475569; gap: 14px; opacity: 0.7;",
                            div {
                                style: "padding: 1.5rem; background: rgba(255,255,255,0.02); border: 1px dashed rgba(255,255,255,0.05); border-radius: 50%; display: flex; align-items: center; justify-content: center; color: #3b4252;",
                                MessageSquare { size: 42 }
                            }
                            span { style: "font-size: 0.85rem; font-weight: 500; font-family: sans-serif; letter-spacing: 0.02em;", "Chat session initialized. Awaiting commands..." }
                        }
                    } else {
                        for msg in messages.read().iter() {
                            div {
                                style: format!("display: flex; flex-direction: column; width: 100%; align-items: {};",
                                    if msg.sender == "Operator" { "flex-end" } else { "flex-start" }
                                ),
                                
                                div {
                                    style: format!("display: flex; gap: 10px; max-width: 80%; align-items: flex-end; flex-direction: {};",
                                        if msg.sender == "Operator" { "row-reverse" } else { "row" }
                                    ),
                                    
                                    // Avatar
                                    div {
                                        style: format!("width: 32px; height: 32px; border-radius: 50%; display: flex; align-items: center; justify-content: center; flex-shrink: 0; box-shadow: 0 4px 8px rgba(0,0,0,0.15); {}",
                                            if msg.sender == "Operator" {
                                                "background: rgba(99, 102, 241, 0.15); border: 1px solid rgba(99, 102, 241, 0.3); color: #818cf8;"
                                            } else {
                                                "background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); color: #94a3b8;"
                                            }
                                        ),
                                        if msg.sender == "Operator" {
                                            User { size: 15 }
                                        } else {
                                            Terminal { size: 15 }
                                        }
                                    }
                                    
                                    // Text Bubble
                                    div {
                                        style: format!("padding: 0.85rem 1.25rem; font-size: 0.92rem; line-height: 1.5; word-break: break-word; white-space: pre-wrap; font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; {}",
                                            if msg.sender == "Operator" {
                                                "background: linear-gradient(135deg, #4f46e5 0%, #6d28d9 100%); color: #ffffff; border-radius: 20px 20px 4px 20px; box-shadow: 0 4px 16px rgba(79, 70, 229, 0.3);"
                                            } else {
                                                "background: rgba(255, 255, 255, 0.045); border: 1px solid rgba(255, 255, 255, 0.06); color: #e2e8f0; border-radius: 20px 20px 20px 4px; backdrop-filter: blur(4px);"
                                            }
                                        ),
                                        "{msg.text}"
                                    }
                                }
                                
                                // Metadata
                                span {
                                    style: "font-size: 0.68rem; color: #475569; margin-top: 5px; padding: 0 42px; font-weight: 500; font-family: monospace; letter-spacing: 0.02em;",
                                    "{msg.sender} • {format_time(msg.timestamp_ms)}"
                                }
                            }
                        }
                    }
                }
                
                // INPUT CONTROL CONTAINER
                div {
                    style: "padding: 1.25rem 1.75rem; background: rgba(10, 11, 15, 0.95); border-top: 1px solid rgba(255, 255, 255, 0.05); backdrop-filter: blur(20px); z-index: 10; display: flex; flex-direction: column; gap: 8px;",
                    
                    div {
                        style: "display: flex; align-items: flex-end; gap: 12px; position: relative; width: 100%;",
                        
                        textarea {
                            id: "chat-input",
                            class: "textarea-focus",
                            style: "flex: 1; background: rgba(255, 255, 255, 0.025); border: 1px solid rgba(255, 255, 255, 0.07); border-radius: 18px; padding: 0.75rem 1.15rem; color: #ffffff; font-size: 0.92rem; outline: none; transition: all 0.25s; box-sizing: border-box; resize: none; min-height: 48px; max-height: 160px; line-height: 1.45; font-family: inherit;",
                            placeholder: match conn_state() {
                                ConnectionState::Connected => "Type a message... (Press Enter to send, Shift+Enter for new line)",
                                ConnectionState::Connecting => "Establishing WebSocket handshake...",
                                ConnectionState::Disconnected => "Disconnected. Click Reconnect to resume chat.",
                                ConnectionState::Error => "WebSocket error. Reconnect required.",
                            },
                            value: "{input_text}",
                            oninput: move |e| input_text.set(e.value().clone()),
                            onkeydown: handle_keydown,
                            disabled: conn_state() != ConnectionState::Connected,
                            autofocus: true,
                        }
                        
                        button {
                            style: format!("width: 48px; height: 48px; border-radius: 50%; display: flex; align-items: center; justify-content: center; border: none; cursor: pointer; transition: all 0.25s; flex-shrink: 0; {}",
                                if conn_state() == ConnectionState::Connected && !input_text().trim().is_empty() {
                                    "background: linear-gradient(135deg, #4f46e5 0%, #7c3aed 100%); color: #ffffff; box-shadow: 0 4px 14px rgba(79, 70, 229, 0.4);"
                                } else {
                                    "background: rgba(255, 255, 255, 0.03); border: 1px solid rgba(255, 255, 255, 0.04); color: #475569; cursor: not-allowed;"
                                }
                            ),
                            onclick: move |_| send_message(),
                            disabled: conn_state() != ConnectionState::Connected || input_text().trim().is_empty(),
                            
                            Send { size: 17 }
                        }
                    }
                }
            }
            
            // SIDEBAR DETAILS PANEL (COLLAPSIBLE)
            if show_sidebar() {
                div {
                    class: "sidebar-slide",
                    style: "width: 320px; height: 100%; background: rgba(13, 15, 22, 0.98); display: flex; flex-direction: column; overflow-y: auto; scrollbar-width: none; flex-shrink: 0; box-shadow: -8px 0 32px rgba(0,0,0,0.25); z-index: 5; border-left: 1px solid rgba(255, 255, 255, 0.03);",
                    
                    // Sidebar Header
                    div {
                        style: "padding: 1.25rem 1.5rem; border-bottom: 1px solid rgba(255, 255, 255, 0.05); display: flex; align-items: center; justify-content: space-between;",
                        h3 { style: "margin: 0; font-size: 0.95rem; font-weight: 700; color: #cbd5e1; letter-spacing: -0.01em; display: flex; align-items: center; gap: 8px;",
                            div { style: "color: #818cf8; display: flex; align-items: center;", Info { size: 15 } }
                            "Active Connection Info"
                        }
                        button {
                            style: "background: transparent; border: none; color: #64748b; cursor: pointer; display: flex; align-items: center; justify-content: center; padding: 4px; border-radius: 6px; transition: color 0.15s;",
                            onclick: move |_| show_sidebar.set(false),
                            X { size: 16 }
                        }
                    }
                    
                    // Content Body
                    div { style: "padding: 1.5rem; display: flex; flex-direction: column; gap: 1.5rem;",
                        
                        if let Some(ref info) = *client_info.read() {
                            {
                                let total_memory_gb = info.total_memory as f64 / 1024.0 / 1024.0 / 1024.0;
                                let admin_label = if info.is_admin { "HIGH" } else { "STANDARD" };
                                let session_owner = format!("{}@{}", info.username, info.hostname);
                                let os_text = format!("{} ({})", info.os_version, info.arch);
                                let uptime_text = formatted_uptime(info.uptime);
                                let active_window_text = info.active_window.as_deref().unwrap_or("None");
                                let public_ip = info.ip_address.as_deref().unwrap_or("Unknown IP");
                                
                                rsx! {
                                    // Section: User & OS
                                    div { style: "display: flex; flex-direction: column; gap: 10px;",
                                        h4 { style: "margin: 0 0 4px 0; font-size: 0.72rem; color: #475569; text-transform: uppercase; font-weight: 700; letter-spacing: 0.08em;", "System Details" }
                                        
                                        // Row: Username / Hostname
                                        div { style: "background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255,255,255,0.04); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 2px;",
                                            span { style: "font-size: 0.7rem; color: #64748b; font-weight: 500;", "Session Owner" }
                                            span { style: "font-size: 0.88rem; font-weight: 600; color: #e2e8f0; font-family: monospace; word-break: break-all;", "{session_owner}" }
                                        }

                                        // Row: OS
                                        div { style: "background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255,255,255,0.04); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 2px;",
                                            span { style: "font-size: 0.7rem; color: #64748b; font-weight: 500;", "Operating System" }
                                            span { style: "font-size: 0.85rem; font-weight: 600; color: #e2e8f0;", "{os_text}" }
                                        }

                                        // Row: Uptime
                                        div { style: "background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255,255,255,0.04); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 2px;",
                                            span { style: "font-size: 0.7rem; color: #64748b; font-weight: 500;", "Uptime" }
                                            span { style: "font-size: 0.85rem; font-weight: 600; color: #38bdf8; font-family: monospace;", "{uptime_text}" }
                                        }
                                    }

                                    // Section: Active Target Activity
                                    div { style: "display: flex; flex-direction: column; gap: 10px;",
                                        h4 { style: "margin: 0 0 4px 0; font-size: 0.72rem; color: #475569; text-transform: uppercase; font-weight: 700; letter-spacing: 0.08em;", "Current State" }
                                        
                                        // Row: Active Window
                                        div { style: "background: rgba(99, 102, 241, 0.04); border: 1px solid rgba(99, 102, 241, 0.1); border-radius: 8px; padding: 12px; display: flex; flex-direction: column; gap: 4px;",
                                            span { style: "font-size: 0.7rem; color: #818cf8; font-weight: 600; display: flex; align-items: center; gap: 6px;", 
                                                div { style: "color: #818cf8; display: flex;", Globe { size: 12 } }
                                                "Active Window"
                                            }
                                            span { style: "font-size: 0.82rem; font-weight: 600; color: #f1f5f9; line-height: 1.4; word-break: break-word;", 
                                                "{active_window_text}"
                                            }
                                        }

                                        // Row: Privilege Escalation Status
                                        div { style: "background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255,255,255,0.04); border-radius: 8px; padding: 10px 12px; display: flex; align-items: center; justify-content: space-between;",
                                            span { style: "font-size: 0.8rem; color: #cbd5e1; font-weight: 500; display: flex; align-items: center; gap: 6px;",
                                                div {
                                                    style: format!("color: {}; display: flex; align-items: center;", if info.is_admin { "#ef4444" } else { "#94a3b8" }),
                                                    Shield { size: 14 }
                                                }
                                                "Admin Privileges"
                                            }
                                            span { 
                                                style: format!("font-size: 0.75rem; font-weight: 700; padding: 2px 8px; border-radius: 4px; {}",
                                                    if info.is_admin {
                                                        "background: rgba(239, 68, 68, 0.15); color: #ef4444; border: 1px solid rgba(239,68,68,0.25);"
                                                    } else {
                                                        "background: rgba(148, 163, 184, 0.1); color: #94a3b8;"
                                                    }
                                                ),
                                                "{admin_label}"
                                            }
                                        }
                                    }

                                    // Section: Hardware & Security
                                    div { style: "display: flex; flex-direction: column; gap: 10px;",
                                        h4 { style: "margin: 0 0 4px 0; font-size: 0.72rem; color: #475569; text-transform: uppercase; font-weight: 700; letter-spacing: 0.08em;", "Hardware & Security" }

                                        // Row: CPU Details
                                        div { style: "background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255,255,255,0.04); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 2px;",
                                            span { style: "font-size: 0.7rem; color: #64748b; font-weight: 500; display: flex; align-items: center; gap: 6px;",
                                                div { style: "color: #64748b; display: flex;", Cpu { size: 13 } }
                                                "CPU ({info.cpu_cores} Cores)"
                                            }
                                            span { style: "font-size: 0.8rem; font-weight: 600; color: #e2e8f0; line-height: 1.3;", "{info.cpu_name}" }
                                        }

                                        // Row: RAM / Memory
                                        div { style: "background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255,255,255,0.04); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 2px;",
                                            span { style: "font-size: 0.7rem; color: #64748b; font-weight: 500; display: flex; align-items: center; gap: 6px;",
                                                div { style: "color: #64748b; display: flex;", HardDrive { size: 13 } }
                                                "Memory (RAM)"
                                            }
                                            span { style: "font-size: 0.8rem; font-weight: 600; color: #e2e8f0;", 
                                                "{total_memory_gb:.1} GB Total"
                                            }
                                        }

                                        // Row: Antivirus
                                        if let Some(ref av_list) = info.antivirus {
                                            if !av_list.is_empty() {
                                                div { style: "background: rgba(16, 185, 129, 0.04); border: 1px solid rgba(16, 185, 129, 0.15); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 4px;",
                                                    span { style: "font-size: 0.7rem; color: #10b981; font-weight: 600; display: flex; align-items: center; gap: 6px;",
                                                        div { style: "color: #10b981; display: flex;", Shield { size: 13 } }
                                                        "Antivirus Software"
                                                    }
                                                    div { style: "display: flex; flex-wrap: wrap; gap: 4px;",
                                                        for av in av_list.iter() {
                                                            span {
                                                                style: "font-size: 0.72rem; font-weight: 600; background: rgba(16, 185, 129, 0.1); color: #34d399; padding: 2px 6px; border-radius: 4px; border: 1px solid rgba(16,185,129,0.1);",
                                                                "{av}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    // Section: Network info
                                    div { style: "display: flex; flex-direction: column; gap: 10px;",
                                        h4 { style: "margin: 0 0 4px 0; font-size: 0.72rem; color: #475569; text-transform: uppercase; font-weight: 700; letter-spacing: 0.08em;", "Network & Geography" }

                                        // Row: Location & IP
                                        div { style: "background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255,255,255,0.04); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 2px;",
                                            span { style: "font-size: 0.7rem; color: #64748b; font-weight: 500;", "Public IP & Location" }
                                            span { style: "font-size: 0.82rem; font-weight: 600; color: #e2e8f0; font-family: monospace;", 
                                                "{public_ip}"
                                            }
                                            if let Some(ref geo) = info.geo_location {
                                                span { style: "font-size: 0.74rem; color: #94a3b8; margin-top: 2px;", "{geo}" }
                                            }
                                        }

                                        // Row: ISP
                                        if let Some(ref isp_name) = info.isp {
                                            div { style: "background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255,255,255,0.04); border-radius: 8px; padding: 10px 12px; display: flex; flex-direction: column; gap: 2px;",
                                                span { style: "font-size: 0.7rem; color: #64748b; font-weight: 500;", "ISP Provider" }
                                                span { style: "font-size: 0.8rem; font-weight: 600; color: #cbd5e1;", "{isp_name}" }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            div {
                                style: "display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 3rem 1rem; gap: 12px; text-align: center;",
                                
                                // Premium 24px Spinner
                                div {
                                    style: "position: relative; width: 24px; height: 24px; display: flex; align-items: center; justify-content: center; margin: 0 auto;",
                                    div {
                                        style: "position: absolute; width: 100%; height: 100%; border: 2px solid rgba(129, 140, 248, 0.1); border-top-color: #818cf8; border-radius: 50%; animation: premium-spin 0.8s infinite linear; box-shadow: 0 0 8px rgba(129, 140, 248, 0.15);"
                                    }
                                }
                                
                                span {
                                    style: "font-size: 11px; font-weight: 700; color: #818cf8; letter-spacing: 0.8px; animation: premium-fade 1.5s infinite ease-in-out; text-transform: uppercase; font-family: monospace;",
                                    "Loading System configuration"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
