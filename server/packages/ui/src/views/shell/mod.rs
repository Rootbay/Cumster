use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use lucide_dioxus::Terminal;
use shared::models::client::ClientInfo;
use shared::models::shell::{ShellResponse, ShellType};
use shared::models::task::TaskResult;
use crate::views::PremiumStyles;

#[component]
pub fn Shell(hwid: String) -> Element {
    let auth = use_context::<AuthState>();
    let tab_state = use_context::<TabState>();
    let display_name = tab_state.tabs.read()
        .iter()
        .find(|t| t.client_hwid.as_deref() == Some(hwid.as_str()))
        .map(|t| {
            let user = t.client_username.as_deref().unwrap_or("Unknown");
            let host = t.client_hostname.as_deref().unwrap_or("Unknown");
            format!("{}@{}", user, host)
        })
        .unwrap_or_else(|| hwid.chars().take(8).collect::<String>());

    let clients = use_resource(move || {
        let auth = auth;
        async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client.get(format!("{}/api/clients", api_url)).send().await {
                    return resp.json::<Vec<ClientInfo>>().await.unwrap_or_default();
                }
            }
            Vec::new()
        }
    });

    let mut selected_shell = use_signal(|| ShellType::Powershell);
    let mut input_val = use_signal(String::new);
    let mut terminal_output = use_signal(String::new);
    let mut is_executing = use_signal(|| false);
    let mut last_result_id = use_signal(|| 0i64);
    let mut active_session_id = use_signal(String::new);

    let is_mounted = use_hook(|| std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)));

    // Clean up active session when the component is unmounted (e.g. window closed)
    let hwid_cleanup = hwid.clone();
    let auth_cleanup = auth;
    use_drop({
        let is_mounted = is_mounted.clone();
        move || {
            is_mounted.store(false, std::sync::atomic::Ordering::SeqCst);
            let session_id = active_session_id.peek().clone();
            if !session_id.is_empty() {
                let api_url = AuthState::api_url();
                let req = shared::models::shell::ShellStreamInput {
                    session_id,
                    data: "exit\n".to_string(),
                };
                let current_hwid = hwid_cleanup.clone();
                let auth = auth_cleanup;
                spawn(async move {
                    if let Some(client) = auth.api_client() {
                        let _ = client
                            .post(format!(
                                "{}/api/clients/{}/execute/stream/input",
                                api_url, current_hwid
                            ))
                            .json(&req)
                            .send()
                            .await;
                    }
                });
            }
        }
    });

    let is_mounted_effect = is_mounted.clone();
    let hwid_clone = hwid.clone();
    let auth_clone = auth;
    use_effect(move || {
        if let Some(client_list) = &*clients.read() {
            if let Some(client) = client_list.iter().find(|c| c.hwid == hwid_clone) {
                let is_windows = client.os_version.to_lowercase().contains("windows");
                let shell_type = if is_windows {
                    ShellType::Powershell
                } else {
                    ShellType::Bash
                };
                selected_shell.set(shell_type.clone());
                
                // Automatically start the interactive stream when the view loads
                if active_session_id.peek().is_empty() && !*is_executing.peek() {
                    is_executing.set(true);
                    let new_session_id = uuid::Uuid::new_v4().to_string();
                    active_session_id.set(new_session_id.clone());

                    terminal_output.set(String::new());

                    let req = shared::models::shell::ShellStreamRequest {
                        shell: shell_type,
                        command: String::new(),
                        session_id: new_session_id.clone(),
                    };

                    let api_url = AuthState::api_url();
                    let auth = auth_clone;
                    let current_hwid = hwid_clone.clone();
                    let is_mounted = is_mounted_effect.clone();
                    spawn(async move {
                        if let Some(c) = auth.api_client() {
                            // Seed last_result_id with the current maximum ID to avoid loading historical output
                            let mut max_id = 0i64;
                            let results_url = format!("{}/api/clients/{}/results?plugin_id=2&desc=true", api_url, current_hwid);
                            if let Ok(resp) = c.get(&results_url).send().await {
                                if let Ok(results) = resp.json::<Vec<TaskResult>>().await {
                                    if let Some(first) = results.first() {
                                        max_id = first.id;
                                    }
                                }
                            }
                            if !is_mounted.load(std::sync::atomic::Ordering::SeqCst) {
                                return;
                            }
                            last_result_id.set(max_id);

                            let _ = c.post(format!("{}/api/clients/{}/execute/stream", api_url, current_hwid))
                                .json(&req)
                                .send()
                                .await;
                        }
                    });
                }
            }
        }
    });

    // Poll for new results every 2 seconds
    let poll_hwid = hwid.clone();
    let is_mounted_future = is_mounted.clone();
    use_future(move || {
        let poll_hwid = poll_hwid.clone();
        let is_mounted = is_mounted_future.clone();
        async move {
            loop {
                crate::sleep(std::time::Duration::from_secs(2)).await;

                if !is_mounted.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }

                if poll_hwid.is_empty() {
                    continue;
                }

                let url = format!(
                    "{}/api/clients/{}/results?plugin_id=2&since_id={}",
                    AuthState::api_url(),
                    poll_hwid,
                    *last_result_id.peek()
                );

                if let Some(client) = auth.api_client() {
                    if let Ok(resp) = client.get(&url).send().await {
                        if !is_mounted.load(std::sync::atomic::Ordering::SeqCst) {
                            break;
                        }
                        if let Ok(results) = resp.json::<Vec<TaskResult>>().await {
                            if !is_mounted.load(std::sync::atomic::Ordering::SeqCst) {
                                break;
                            }
                            for result in results {
                                if result.id > *last_result_id.peek() {
                                    last_result_id.set(result.id);
                                }

                                if let Some(data) = &result.data {
                                    // Try streaming response first
                                    if let Ok(stream_resp) =
                                        serde_json::from_value::<
                                            shared::models::shell::ShellStreamOutput,
                                        >(data.clone())
                                    {
                                        let mut out = String::new();
                                        if let Some(stdout) = &stream_resp.stdout {
                                            out.push_str(stdout);
                                        }
                                        if let Some(stderr) = &stream_resp.stderr {
                                            out.push_str(stderr);
                                        }
                                        if let Some(code) = stream_resp.exit_code {
                                            if code != 0 {
                                                out.push_str(&format!(
                                                    "\n[Process Exited: {}]\n",
                                                    code
                                                ));
                                            } else {
                                                out.push('\n');
                                            }
                                            if *active_session_id.peek() == stream_resp.session_id {
                                                active_session_id.set(String::new());
                                            }
                                            is_executing.set(false);
                                        }
                                        terminal_output.with_mut(|t| t.push_str(&out));
                                    } else if let Ok(shell_resp) =
                                        serde_json::from_value::<ShellResponse>(data.clone())
                                    {
                                        // Legacy single-shot response
                                        let mut out = String::new();
                                        if !shell_resp.stdout.is_empty() {
                                            out.push_str(&shell_resp.stdout);
                                        }
                                        if !shell_resp.stderr.is_empty() {
                                            out.push_str(&shell_resp.stderr);
                                        }
                                        if let Some(code) = shell_resp.exit_code {
                                            if code != 0 {
                                                out.push_str(&format!("\n[Exit Code: {}]\n", code));
                                            } else {
                                                out.push('\n');
                                            }
                                        }
                                        if out.is_empty() {
                                            out.push_str("[No output]\n");
                                        }
                                        terminal_output.with_mut(|t| t.push_str(&out));
                                        is_executing.set(false);
                                    }
                                } else if let Some(msg) = &result.message {
                                    terminal_output.with_mut(|t| {
                                        t.push_str(&format!("[{}] {}\n", result.status, msg));
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    let is_mounted_submit = is_mounted.clone();
    let hwid_submit = hwid.clone();
    let mut submit_command = move || {
        let current_hwid = hwid_submit.clone();
        if current_hwid.is_empty() || input_val().trim().is_empty() {
            return;
        }

        let cmd = input_val().clone();
        input_val.set(String::new());

        let session_id = active_session_id().clone();
        let api_url = AuthState::api_url();

        if session_id.is_empty() {
            // Start a new interactive shell session
            is_executing.set(true);

            let cmd_lower = cmd.trim().to_lowercase();
            let (shell_type, startup_cmd) = if cmd_lower == "cmd" || cmd_lower == "cmd.exe" {
                selected_shell.set(ShellType::Cmd);
                (ShellType::Cmd, String::new())
            } else if cmd_lower == "powershell" || cmd_lower == "powershell.exe" {
                selected_shell.set(ShellType::Powershell);
                (ShellType::Powershell, String::new())
            } else if cmd_lower == "bash" {
                selected_shell.set(ShellType::Bash);
                (ShellType::Bash, String::new())
            } else if cmd_lower == "sh" {
                selected_shell.set(ShellType::Sh);
                (ShellType::Sh, String::new())
            } else {
                (selected_shell(), cmd.clone())
            };

            let new_session_id = uuid::Uuid::new_v4().to_string();
            active_session_id.set(new_session_id.clone());

            terminal_output.with_mut(|out| {
                out.push_str(&format!(
                    "{}\n",
                    cmd
                ))
            });

            let req = shared::models::shell::ShellStreamRequest {
                shell: shell_type,
                command: startup_cmd,
                session_id: new_session_id.clone(),
            };

            let is_mounted = is_mounted_submit.clone();
            spawn(async move {
                if let Some(client) = auth.api_client() {
                    match client
                        .post(format!(
                            "{}/api/clients/{}/execute/stream",
                            api_url, current_hwid
                        ))
                        .json(&req)
                        .send()
                        .await
                    {
                        Ok(resp) => {
                            if !is_mounted.load(std::sync::atomic::Ordering::SeqCst) {
                                return;
                            }
                            if !resp.status().is_success() {
                                let body = resp.text().await.unwrap_or_default();
                                terminal_output
                                    .with_mut(|out| out.push_str(&format!("[Error] {}\n", body)));
                                active_session_id.set(String::new());
                                is_executing.set(false);
                            }
                        }
                        Err(_) => {
                            if !is_mounted.load(std::sync::atomic::Ordering::SeqCst) {
                                return;
                            }
                            terminal_output
                                .with_mut(|out| out.push_str("[Error connecting to API]\n"));
                            active_session_id.set(String::new());
                            is_executing.set(false);
                        }
                    }
                }
            });
        } else {
            // Send input to existing session
            terminal_output.with_mut(|out| out.push_str(&format!("{}\n", cmd)));
            let req = shared::models::shell::ShellStreamInput {
                session_id: session_id.clone(),
                data: format!("{cmd}\n"),
            };

            spawn(async move {
                if let Some(client) = auth.api_client() {
                    let _ = client
                        .post(format!(
                            "{}/api/clients/{}/execute/stream/input",
                            api_url, current_hwid
                        ))
                        .json(&req)
                        .send()
                        .await;
                }
            });
        }
    };

    let hwid_terminate = hwid.clone();
    let auth_terminate = auth;
    let _terminate_session = move || {
        let session_id = active_session_id().clone();
        if !session_id.is_empty() {
            let api_url = AuthState::api_url();
            let req = shared::models::shell::ShellStreamInput {
                session_id: session_id.clone(),
                data: "exit\n".to_string(),
            };
            let current_hwid = hwid_terminate.clone();
            let auth = auth_terminate;
            spawn(async move {
                if let Some(client) = auth.api_client() {
                    let _ = client
                        .post(format!(
                            "{}/api/clients/{}/execute/stream/input",
                            api_url, current_hwid
                        ))
                        .json(&req)
                        .send()
                        .await;
                }
            });
        }
        active_session_id.set(String::new());
        is_executing.set(false);
        terminal_output.with_mut(|out| out.push_str("\n[Session terminated]\n"));
    };

    let handle_keydown = move |e: Event<KeyboardData>| {
        if e.key() == Key::Enter {
            e.prevent_default();
            submit_command();
        }
    };

    // Auto-scroll effect whenever new output is appended to the terminal display
    use_effect(move || {
        let _out = terminal_output(); // track dependency
        let _ = document::eval("
            setTimeout(() => {
                const el = document.getElementById('terminal-viewport');
                if (el) {
                    el.scrollTop = el.scrollHeight;
                }
            }, 30);
        ");
    });

    // Dynamically update the window title to match the active shell name
    let active_shell_type = selected_shell();
    use_effect(move || {
        let title = match active_shell_type {
            ShellType::Powershell => "PowerShell",
            ShellType::Cmd => "Command Prompt",
            ShellType::Bash => "Bash",
            ShellType::Sh => "Sh",
        };
        let _ = document::eval(&format!("document.title = '{}';", title));
    });

    let focus_terminal = move |_| {
        let _ = document::eval("
            const el = document.getElementById('terminal-input');
            if (el) {
                el.focus();
            }
        ");
    };

    let active_session_empty = active_session_id().is_empty();

    // Dynamically split terminal output to extract the active shell prompt on the last line
    let term_out = terminal_output();
    let (history, active_prompt) = if let Some(last_newline_idx) = term_out.rfind('\n') {
        let (hist, prompt) = term_out.split_at(last_newline_idx + 1);
        (hist, prompt)
    } else {
        ("", term_out.as_str())
    };

    let prompt_to_show = if active_session_empty {
        "C:\\Cumster>"
    } else {
        active_prompt
    };

    rsx! {
        div { class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-transparent",
            
            // Toolbar
            div { class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
                // Left Side (Icon + Name)
                div { class: "flex items-center gap-2",
                    Terminal { size: 13, style: "color: var(--accent);" }
                    span { class: "text-xs font-medium text-[var(--text-primary)]", "{display_name}" }
                }
                
                // Right Side (Controls)
                div { class: "flex items-center gap-2",
                    span { class: "text-[10px] text-[var(--text-secondary)]",
                        if active_session_empty { "Not Connected" } else { "Connected" }
                    }
                }
            }

            // Unified Terminal Viewport
            div {
                id: "terminal-viewport",
                onclick: focus_terminal,
                class: "flex-1 flex flex-col p-4 bg-[#0a0a0f] text-[0.95rem] text-[#e5e7eb] overflow-y-auto outline-none font-['Cascadia_Mono','Cascadia_Code',Consolas,'Fira_Code',monospace]",
                style: "scrollbar-width: thin; scrollbar-color: rgba(255,255,255,0.15) transparent;",

                // Historical Output Buffer
                if !history.is_empty() {
                    pre { style: "margin: 0; font-family: inherit; font-size: inherit; white-space: pre-wrap; word-break: break-all; color: inherit; line-height: 1.4;",
                        "{history}"
                    }
                }

                // Active Prompt Line and Flex-expanding Input
                div { style: "display: flex; align-items: baseline; width: 100%; margin-top: 0.1rem; font-family: inherit; font-size: inherit;",
                    span {
                        style: format!(
                            "white-space: pre-wrap; word-break: break-all; font-weight: bold; flex-shrink: 0; {}",
                            if active_session_empty { "color: #fbbf24;" } else { "color: inherit;" },
                        ),
                        "{prompt_to_show}"
                    }

                    input {
                        id: "terminal-input",
                        style: "flex: 1; background: transparent; border: none; outline: none; color: #ffffff; font-family: inherit; font-size: inherit; padding: 0; margin: 0; box-shadow: none; caret-color: #ffffff; min-width: 50px;",
                        placeholder: if active_session_empty { "Enter startup command (e.g. cmd.exe) to begin stream..." } else { "" },
                        value: "{input_val}",
                        oninput: move |e| input_val.set(e.value().clone()),
                        onkeydown: handle_keydown,
                        autofocus: true,
                    }
                }

                // Loading/starting banner
                if is_executing() && active_session_empty {
                    div { style: "color: #fbbf24; margin-top: 0.5rem; font-size: 0.9rem;",
                        "⏳ Starting interactive stream. Awaiting client connection..."
                    }
                }
            }
        }
    }
}

#[component]
pub fn ShellWindow(hwid: String) -> Element {
    rsx! {
        PremiumStyles {}
        div { style: "height: 100vh; overflow: hidden; display: flex; flex-direction: column; box-sizing: border-box; background: #0c0c0c;",
            Shell { hwid }
        }
    }
}
