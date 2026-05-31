use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use lucide_dioxus::{Terminal, RefreshCw, CircleX};
use shared::models::client::ClientInfo;
use shared::models::shell::{ShellResponse, ShellType};
use shared::models::task::TaskResult;
use crate::views::PremiumStyles;
use crate::components::{Dropdown, DropdownOption};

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

    let clients = use_resource({
        let hwid = hwid.clone();
        move || {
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
        }
    });

    let mut selected_shell = use_signal(|| ShellType::Powershell);
    let mut input_val = use_signal(String::new);
    let mut terminal_output = use_signal(String::new);
    let mut is_executing = use_signal(|| false);
    let mut last_result_id = use_signal(|| 0i64);
    let mut active_session_id = use_signal(String::new);
    let mut fast_polls_remaining = use_signal(|| 0u32);
    let mut is_spawning = use_signal(|| false);
    let mut command_history = use_signal(Vec::<String>::new);
    let mut history_index = use_signal(|| None::<usize>);

    let is_mounted = use_hook(|| std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)));

    // Clean up active session when the component is unmounted (e.g. window closed)
    let hwid_cleanup = hwid.clone();
    let auth_cleanup = auth;
    use_drop({
        let is_mounted = is_mounted.clone();
        let active_session_id = active_session_id.clone();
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

    // Helper to start the stream on-demand
    let start_shell_stream = {
        let hwid_clone = hwid_clone.clone();
        let is_mounted_effect = is_mounted_effect.clone();
        let mut active_session_id = active_session_id.clone();
        let mut is_executing = is_executing.clone();
        let mut terminal_output = terminal_output.clone();
        let mut last_result_id = last_result_id.clone();
        let mut fast_polls_remaining = fast_polls_remaining.clone();
        let mut is_spawning = is_spawning.clone();
        move |shell_type: ShellType| {
            is_spawning.set(true);
            fast_polls_remaining.set(25);
            let current_hwid = hwid_clone.clone();
            let api_url = AuthState::api_url();
            let auth = auth_clone;
            let is_mounted = is_mounted_effect.clone();

            // If an old session is active, exit it first
            let old_session = active_session_id.peek().clone();
            if !old_session.is_empty() {
                let req_exit = shared::models::shell::ShellStreamInput {
                    session_id: old_session,
                    data: "exit\n".to_string(),
                };
                let c_hwid = current_hwid.clone();
                let c_api = api_url.clone();
                let c_auth = auth;
                spawn(async move {
                    if let Some(client) = c_auth.api_client() {
                        let _ = client
                            .post(format!("{}/api/clients/{}/execute/stream/input", c_api, c_hwid))
                            .json(&req_exit)
                            .send()
                            .await;
                    }
                });
            }

            is_executing.set(true);
            let new_session_id = uuid::Uuid::new_v4().to_string();
            active_session_id.set(new_session_id.clone());

            terminal_output.set(String::new());

            let req = shared::models::shell::ShellStreamRequest {
                shell: shell_type,
                command: String::new(),
                session_id: new_session_id.clone(),
            };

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
    };

    use_effect({
        let start_shell_stream = start_shell_stream.clone();
        let hwid_clone = hwid_clone.clone();
        let mut selected_shell = selected_shell.clone();
        let active_session_id = active_session_id.clone();
        let is_executing = is_executing.clone();
        move || {
            if let Some(client_list) = &*clients.read() {
                if let Some(client) = client_list.iter().find(|c| c.hwid == hwid_clone) {
                    let is_windows = client.os_version.to_lowercase().contains("windows");
                    let shell_type = if is_windows {
                        ShellType::Powershell
                    } else {
                        ShellType::Bash
                    };
                    
                    // Automatically start the interactive stream when the view loads
                    if active_session_id.peek().is_empty() && !*is_executing.peek() {
                        selected_shell.set(shell_type.clone());
                        let mut start = start_shell_stream.clone();
                        start(shell_type);
                    }
                }
            }
        }
    });

    // Poll for new results with adaptive countdown scheduler
    let poll_hwid = hwid.clone();
    let is_mounted_future = is_mounted.clone();
    use_future({
        let mut last_result_id = last_result_id.clone();
        let mut active_session_id = active_session_id.clone();
        let mut is_executing = is_executing.clone();
        let mut terminal_output = terminal_output.clone();
        let mut fast_polls_remaining = fast_polls_remaining.clone();
        let mut is_spawning = is_spawning.clone();
        move || {
            let poll_hwid = poll_hwid.clone();
            let is_mounted = is_mounted_future.clone();
            async move {
                loop {
                    let fast_remaining = *fast_polls_remaining.peek();
                    let sleep_ms = if fast_remaining > 0 {
                        fast_polls_remaining.set(fast_remaining.saturating_sub(1));
                        150
                    } else {
                        1500
                    };
                    crate::sleep(std::time::Duration::from_millis(sleep_ms)).await;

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
                                if !results.is_empty() {
                                    fast_polls_remaining.set(25);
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
                                            if stream_resp.session_id != *active_session_id.peek() {
                                                continue;
                                            }
                                            is_spawning.set(false);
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
        }
    });

    let is_mounted_submit = is_mounted.clone();
    let hwid_submit = hwid.clone();
    let submit_command = {
        let mut selected_shell = selected_shell.clone();
        let mut active_session_id = active_session_id.clone();
        let mut is_executing = is_executing.clone();
        let mut terminal_output = terminal_output.clone();
        let mut input_val = input_val.clone();
        let mut fast_polls_remaining = fast_polls_remaining.clone();
        let mut command_history = command_history.clone();
        let mut history_index = history_index.clone();
        move || {
            let current_hwid = hwid_submit.clone();
            if current_hwid.is_empty() || input_val().trim().is_empty() {
                return;
            }
            fast_polls_remaining.set(25);

            let cmd = input_val().clone();
            command_history.with_mut(|h| {
                if h.last() != Some(&cmd) {
                    h.push(cmd.clone());
                }
            });
            history_index.set(None);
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
                    let trimmed = out.trim_end_matches(|c| c == '\r' || c == '\n');
                    *out = format!("{}{}\n", trimmed, cmd);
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
                terminal_output.with_mut(|out| {
                    let trimmed = out.trim_end_matches(|c| c == '\r' || c == '\n');
                    *out = format!("{}{}\n", trimmed, cmd);
                });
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
        }
    };

    let hwid_terminate = hwid.clone();
    let auth_terminate = auth;
    let terminate_session = {
        let mut active_session_id = active_session_id.clone();
        let mut is_executing = is_executing.clone();
        let mut terminal_output = terminal_output.clone();
        move || {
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
        }
    };

    let handle_keydown = {
        let submit_command = submit_command.clone();
        let command_history = command_history.clone();
        let mut history_index = history_index.clone();
        let mut input_val = input_val.clone();
        move |e: Event<KeyboardData>| {
            if e.key() == Key::Enter {
                e.prevent_default();
                let mut run_submit = submit_command.clone();
                run_submit();
            } else if e.key() == Key::ArrowUp {
                e.prevent_default();
                let history = command_history.read();
                if !history.is_empty() {
                    let current_idx = *history_index.peek();
                    let next_idx = match current_idx {
                        Some(idx) => if idx > 0 { Some(idx - 1) } else { Some(0) },
                        None => Some(history.len() - 1),
                    };
                    if let Some(idx) = next_idx {
                        history_index.set(Some(idx));
                        input_val.set(history[idx].clone());
                    }
                }
            } else if e.key() == Key::ArrowDown {
                e.prevent_default();
                let history = command_history.read();
                if !history.is_empty() {
                    let current_idx = *history_index.peek();
                    if let Some(idx) = current_idx {
                        if idx + 1 < history.len() {
                            history_index.set(Some(idx + 1));
                            input_val.set(history[idx + 1].clone());
                        } else {
                            history_index.set(None);
                            input_val.set(String::new());
                        }
                    }
                }
            }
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

    let is_windows_target = if let Some(client_list) = &*clients.read() {
        client_list.iter()
            .find(|c| c.hwid == hwid)
            .map(|c| c.os_version.to_lowercase().contains("windows"))
            .unwrap_or(false)
    } else {
        false
    };

    let is_emulated = is_windows_target && matches!(selected_shell(), ShellType::Bash | ShellType::Sh);

    let active_session_empty = active_session_id().is_empty();

    // Dynamically split terminal output to extract the active shell prompt on the last line
    let term_out = terminal_output();
    let (history, prompt_to_show) = if active_session_empty {
        let default_prompt = match selected_shell() {
            ShellType::Powershell | ShellType::Cmd => "C:\\Cumster>",
            _ => "cumster@c2:~$ ",
        };
        ("", default_prompt.to_string())
    } else {
        if term_out.ends_with('\n') || term_out.ends_with('\r') {
            (term_out.as_str(), "".to_string())
        } else if let Some(last_newline_idx) = term_out.rfind('\n') {
            let (hist, prompt) = term_out.split_at(last_newline_idx + 1);
            (hist, prompt.to_string())
        } else {
            ("", term_out.to_string())
        }
    };

    let shell_options = if is_windows_target {
        vec![
            DropdownOption::new("powershell", "PowerShell (Windows)"),
            DropdownOption::new("cmd", "Command Prompt (Windows)"),
            DropdownOption::new("bash", "Bash (POSIX Emulated)"),
            DropdownOption::new("sh", "Sh (POSIX Emulated)"),
        ]
    } else {
        vec![
            DropdownOption::new("bash", "Bash (Linux/macOS)"),
            DropdownOption::new("sh", "Sh (POSIX Shell)"),
        ]
    };

    let current_shell_id = match selected_shell() {
        ShellType::Powershell => "powershell",
        ShellType::Cmd => "cmd",
        ShellType::Bash => "bash",
        ShellType::Sh => "sh",
    }.to_string();

    let on_shell_change = {
        let start_shell_stream = start_shell_stream.clone();
        let mut selected_shell = selected_shell.clone();
        move |new_id: String| {
            let shell = match new_id.as_str() {
                "cmd" => ShellType::Cmd,
                "bash" => ShellType::Bash,
                "sh" => ShellType::Sh,
                _ => ShellType::Powershell,
            };
            selected_shell.set(shell.clone());
            let mut start = start_shell_stream.clone();
            start(shell);
        }
    };

    rsx! {
        style {
            r#"
            @import url('https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;500;600&family=Inter:wght@300;400;500;600&display=swap');
            #terminal-viewport::-webkit-scrollbar {{
                width: 5px;
                height: 5px;
            }}
            #terminal-viewport::-webkit-scrollbar-track {{
                background: transparent;
            }}
            #terminal-viewport::-webkit-scrollbar-thumb {{
                background: rgba(255, 255, 255, 0.05);
                border-radius: 2px;
            }}
            #terminal-viewport::-webkit-scrollbar-thumb:hover {{
                background: rgba(255, 255, 255, 0.15);
            }}
            "#
        }

        div { class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-transparent",
            
            // Toolbar
            div { class: "flex items-center justify-between px-3 py-1.5 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
                // Left Side (Icon + Name + Emulation Badge)
                div { class: "flex items-center gap-2",
                    Terminal { size: 12, style: "color: var(--accent);" }
                    span { class: "text-[11px] font-medium text-[var(--text-primary)]", "{display_name}" }
                    
                    if is_emulated {
                        span {
                            class: "flex items-center gap-1 px-1.5 py-0.5 rounded-[2px] text-[9px] font-semibold border transition-colors",
                            style: "background: rgba(255, 123, 36, 0.08); border-color: rgba(255, 123, 36, 0.2); color: var(--accent); cursor: default; box-shadow: 0 0 8px rgba(255, 123, 36, 0.05);",
                            "⚡ POSIX Emulated"
                        }
                    }
                }
                
                // Right Side (Shell Selector Dropdown + Session Actions)
                div { class: "flex items-center gap-2",
                    div { style: "width: 170px;",
                        Dropdown {
                            options: shell_options,
                            selected_id: current_shell_id.clone(),
                            on_select: on_shell_change,
                            button_class: "flex items-center justify-between w-full px-2 py-0.5 text-[10px] bg-transparent border border-[var(--border-subtle)] rounded-[2px] text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)] transition-colors cursor-pointer",
                            menu_width: "170px".to_string(),
                            right_align: true,
                        }
                    }

                    if !active_session_empty {
                        button {
                            class: "btn-premium-secondary flex items-center gap-1 cursor-pointer",
                            style: "padding: 2px 7px; font-size: 10px; border-color: rgba(239, 68, 68, 0.25) !important; color: #ef4444 !important; hover:bg-red-500/10",
                            onclick: move |_| {
                                let mut term = terminate_session.clone();
                                term();
                            },
                            CircleX { size: 11 }
                            "Reset Session"
                        }
                    } else if is_spawning() {
                        button {
                            class: "btn-premium-primary flex items-center gap-1.5 opacity-60 cursor-default",
                            style: "padding: 2px 7px; font-size: 10px;",
                            disabled: true,
                            span {
                                class: "w-1.5 h-1.5 rounded-full bg-white",
                                style: "box-shadow: 0 0 6px #ffffff; animation: premium-fade 1.2s infinite ease-in-out;"
                            }
                            "Spawning..."
                        }
                    } else {
                        button {
                            class: "btn-premium-primary flex items-center gap-1 cursor-pointer",
                            style: "padding: 2px 7px; font-size: 10px;",
                            onclick: move |_| {
                                let mut start = start_shell_stream.clone();
                                start(selected_shell());
                            },
                            RefreshCw { size: 11 }
                            "Spawn Stream"
                        }
                    }
                }
            }

            // Unified Terminal Viewport
            div {
                id: "terminal-viewport",
                onclick: focus_terminal,
                class: "flex-1 flex flex-col p-4 bg-[#030305] text-[0.76rem] text-[#e2e8f0] overflow-y-auto outline-none font-['JetBrains_Mono','Fira_Code','Cascadia_Mono',monospace]",
                style: "scrollbar-width: thin; scrollbar-color: rgba(255,255,255,0.08) transparent; line-height: 1.38; font-weight: 400; letter-spacing: 0.02em;",

                // Historical Output Buffer
                if !history.is_empty() {
                    pre { style: "margin: 0; font-family: inherit; font-size: inherit; white-space: pre-wrap; word-break: break-all; color: inherit; line-height: inherit; font-weight: inherit;",
                        "{history}"
                    }
                }

                // Active Prompt Line and Flex-expanding Input
                div { style: "display: flex; align-items: baseline; width: 100%; margin-top: 0.1rem; font-family: inherit; font-size: inherit; font-weight: inherit;",
                    span {
                        style: format!(
                            "white-space: pre-wrap; word-break: break-all; font-weight: 500; flex-shrink: 0; {}",
                            if active_session_empty { "color: var(--accent);" } else { "color: inherit;" },
                        ),
                        "{prompt_to_show}"
                    }

                    input {
                        id: "terminal-input",
                        disabled: is_spawning(),
                        style: format!(
                            "flex: 1; background: transparent; border: none; outline: none; color: #ffffff; font-family: inherit; font-size: inherit; font-weight: inherit; padding: 0; margin: 0; box-shadow: none; caret-color: #ffffff; min-width: 50px; opacity: {};",
                            if is_spawning() { 0.4 } else { 1.0 }
                        ),
                        placeholder: if is_spawning() {
                            "Spawning interactive stream..."
                        } else if active_session_empty {
                            "Enter startup command to begin stream..."
                        } else {
                            ""
                        },
                        value: input_val.clone(),
                        oninput: move |e| {
                            let mut val = input_val.clone();
                            val.set(e.value().clone());
                        },
                        onkeydown: handle_keydown,
                        autofocus: true,
                    }
                }

                // Loading/starting banner
                if is_executing() && active_session_empty {
                    div {
                        class: "flex items-center gap-1.5",
                        style: "color: var(--accent); margin-top: 0.5rem; font-size: 0.8rem; font-family: inherit;",
                        span {
                            class: "w-1.5 h-1.5 rounded-full bg-[var(--accent)]",
                            style: "box-shadow: 0 0 8px var(--accent); animation: premium-fade 1.2s infinite ease-in-out;"
                        }
                        span { "Spawning interactive {current_shell_id} stream..." }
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
        div { style: "height: 100vh; overflow: hidden; display: flex; flex-direction: column; box-sizing: border-box; background: #030305;",
            Shell { hwid }
        }
    }
}
