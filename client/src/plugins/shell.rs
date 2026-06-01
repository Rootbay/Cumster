use anyhow::Result;
use async_trait::async_trait;
use shared::models::shell::{
    ShellRequest, ShellResponse, ShellStreamInput, ShellStreamOutput, ShellStreamRequest, ShellType,
};
use shared::protocol::command::{ACTION_EXECUTE_CMD, ACTION_EXECUTE_STREAM, ACTION_STREAM_INPUT};
use shared::protocol::response::{ClientResponse, ResponseStatus};
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::sync::{Mutex, mpsc};

use super::Plugin;

pub struct ShellPlugin {
    pub response_sender: mpsc::Sender<ClientResponse>,
    pub streaming_active: Arc<crate::plugins::StreamingState>,
    /// Arc-wrapped so background exit-watcher tasks can remove completed sessions.
    pub active_sessions: Arc<Mutex<HashMap<String, mpsc::UnboundedSender<String>>>>,
}

impl ShellPlugin {
    pub fn new(
        response_sender: mpsc::Sender<ClientResponse>,
        streaming_active: Arc<crate::plugins::StreamingState>,
    ) -> Self {
        Self {
            response_sender,
            streaming_active,
            active_sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl Plugin for ShellPlugin {
    fn id(&self) -> u16 {
        2
    }

    fn name(&self) -> &'static str {
        "shell"
    }

    async fn handle_message(&self, action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if action_id == ACTION_EXECUTE_CMD {
            let req: ShellRequest = bincode::deserialize(payload)?;
            tracing::info!("Executing shell command: {:?}", req.command);

            let is_windows = cfg!(target_os = "windows");
            let self_pid = std::process::id().to_string();
            let mut cmd_to_run = req.command.replace("%SELF_PID%", &self_pid);

            let (shell_cmd, arg_flag) = match req.shell {
                ShellType::Cmd => ("cmd", "/c"),
                ShellType::Powershell => ("powershell", "-c"),
                ShellType::Bash => {
                    if is_windows && !has_command("bash") {
                        cmd_to_run = translate_posix_to_powershell(&req.command);
                        ("powershell", "-c")
                    } else {
                        ("bash", "-c")
                    }
                }
                ShellType::Sh => {
                    if is_windows && !has_command("sh") && !has_command("bash") {
                        cmd_to_run = translate_posix_to_powershell(&req.command);
                        ("powershell", "-c")
                    } else {
                        ("sh", "-c")
                    }
                }
            };

            let output = Command::new(shell_cmd)
                .arg(arg_flag)
                .arg(&cmd_to_run)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .await?;

            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();

            let resp = ShellResponse {
                stdout,
                stderr,
                exit_code: output.status.code(),
            };

            let encoded = bincode::serialize(&resp)?;
            return Ok(Some(encoded));
        } else if action_id == ACTION_EXECUTE_STREAM {
            let req: ShellStreamRequest = bincode::deserialize(payload)?;
            tracing::info!(
                "Starting interactive shell stream: session_id={}",
                req.session_id
            );

            let is_windows = cfg!(target_os = "windows");
            let mut use_translation = false;

            let shell_cmd = match req.shell {
                ShellType::Cmd => "cmd",
                ShellType::Powershell => "powershell",
                ShellType::Bash => {
                    if is_windows && !has_command("bash") {
                        use_translation = true;
                        "powershell"
                    } else {
                        "bash"
                    }
                }
                ShellType::Sh => {
                    if is_windows && !has_command("sh") && !has_command("bash") {
                        use_translation = true;
                        "powershell"
                    } else {
                        "sh"
                    }
                }
            };

            let mut cmd = Command::new(shell_cmd);
            cmd.stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            if shell_cmd == "cmd" {
                cmd.arg("/Q");
            } else if shell_cmd == "powershell" {
                cmd.arg("-NoLogo");
            }

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    tracing::error!("Failed to start shell stream: {}", e);
                    let resp = ShellStreamOutput {
                        session_id: req.session_id.clone(),
                        stdout: None,
                        stderr: Some(format!("Failed to start shell: {e}")),
                        exit_code: Some(-1),
                    };
                    return Ok(Some(bincode::serialize(&resp)?));
                }
            };

            let mut stdin = child.stdin.take().ok_or_else(|| anyhow::anyhow!("Failed to open stdin"))?;
            let mut stdout = child.stdout.take().ok_or_else(|| anyhow::anyhow!("Failed to open stdout"))?;
            let mut stderr = child.stderr.take().ok_or_else(|| anyhow::anyhow!("Failed to open stderr"))?;

            // Send emulation notice immediately if we are using the translation layer
            if use_translation {
                let notice = "\r\n[System Emulated POSIX/Bash active: Translating POSIX commands to PowerShell]\r\n\r\n";
                let resp = ShellStreamOutput {
                    session_id: req.session_id.clone(),
                    stdout: Some(notice.to_string()),
                    stderr: None,
                    exit_code: None,
                };
                if let Ok(encoded) = bincode::serialize(&resp) {
                    let _ = self.response_sender.send(ClientResponse {
                        origin_plugin_id: 2,
                        status: ResponseStatus::Success,
                        message: None,
                        data: Some(encoded),
                    }).await;
                }
            }

            let (input_tx, mut input_rx) = mpsc::unbounded_channel::<String>();
            {
                let mut sessions = self.active_sessions.lock().await;
                sessions.insert(req.session_id.clone(), input_tx.clone());
            }

            if !req.command.is_empty() {
                let mut command = req.command.clone();
                if !command.ends_with('\n') {
                    command.push('\n');
                }
                let _ = input_tx.send(command);
            }

            self.streaming_active
                .shell
                .store(true, std::sync::atomic::Ordering::SeqCst);

            let session_id_stdin = req.session_id.clone();
            tokio::spawn(async move {
                while let Some(mut input) = input_rx.recv().await {
                    if use_translation {
                        input = translate_posix_to_powershell(&input);
                    }
                    if let Err(e) = stdin.write_all(input.as_bytes()).await {
                        tracing::error!(
                            "Failed to write to stdin for session {}: {}",
                            session_id_stdin,
                            e
                        );
                        break;
                    }
                    let _ = stdin.flush().await;
                }
            });

            let session_id_stdout = req.session_id.clone();
            let response_sender_out = self.response_sender.clone();
            tokio::spawn(async move {
                let mut buffer = [0u8; 1024];
                loop {
                    match stdout.read(&mut buffer).await {
                        Ok(0) => break,
                        Ok(n) => {
                            let text = String::from_utf8_lossy(&buffer[..n]).to_string();
                            let resp = ShellStreamOutput {
                                session_id: session_id_stdout.clone(),
                                stdout: Some(text),
                                stderr: None,
                                exit_code: None,
                            };
                            if let Ok(encoded) = bincode::serialize(&resp) {
                                let _ = response_sender_out
                                    .send(ClientResponse {
                                        origin_plugin_id: 2,
                                        status: ResponseStatus::Success,
                                        message: None,
                                        data: Some(encoded),
                                    })
                                    .await;
                            }
                        }
                        Err(e) => {
                            tracing::error!(
                                "Error reading stdout for session {}: {}",
                                session_id_stdout,
                                e
                            );
                            break;
                        }
                    }
                }
            });

            let session_id_stderr = req.session_id.clone();
            let response_sender_err = self.response_sender.clone();
            tokio::spawn(async move {
                let mut buffer = [0u8; 1024];
                loop {
                    match stderr.read(&mut buffer).await {
                        Ok(0) => break,
                        Ok(n) => {
                            let text = String::from_utf8_lossy(&buffer[..n]).to_string();
                            let resp = ShellStreamOutput {
                                session_id: session_id_stderr.clone(),
                                stdout: None,
                                stderr: Some(text),
                                exit_code: None,
                            };
                            if let Ok(encoded) = bincode::serialize(&resp) {
                                let _ = response_sender_err
                                    .send(ClientResponse {
                                        origin_plugin_id: 2,
                                        status: ResponseStatus::Success,
                                        message: None,
                                        data: Some(encoded),
                                    })
                                    .await;
                            }
                        }
                        Err(e) => {
                            tracing::error!(
                                "Error reading stderr for session {}: {}",
                                session_id_stderr,
                                e
                            );
                            break;
                        }
                    }
                }
            });

            // Wait for process exit: send the exit code, prune the session map, and
            // clear streaming_active so the connection loop doesn't block indefinitely.
            let session_id_exit = req.session_id.clone();
            let response_sender_exit = self.response_sender.clone();
            let streaming_active_exit = self.streaming_active.clone();
            let active_sessions_exit = self.active_sessions.clone();
            tokio::spawn(async move {
                let status = child.wait().await;
                let exit_code = status.map_or(-1, |s| s.code().unwrap_or(0));

                let resp = ShellStreamOutput {
                    session_id: session_id_exit.clone(),
                    stdout: None,
                    stderr: None,
                    exit_code: Some(exit_code),
                };

                if let Ok(encoded) = bincode::serialize(&resp) {
                    let _ = response_sender_exit
                        .send(ClientResponse {
                            origin_plugin_id: 2,
                            status: ResponseStatus::Success,
                            message: None,
                            data: Some(encoded),
                        })
                        .await;
                }

                // Remove the completed session so the HashMap doesn't grow unboundedly.
                let remaining_sessions = {
                    let mut sessions = active_sessions_exit.lock().await;
                    sessions.remove(&session_id_exit);
                    sessions.len()
                };
                tracing::debug!(
                    "Shell session '{}' removed from active_sessions, {} remaining",
                    session_id_exit,
                    remaining_sessions
                );

                // Clear the streaming flag only if no other active shell sessions remain.
                if remaining_sessions == 0 {
                    streaming_active_exit
                        .shell
                        .store(false, std::sync::atomic::Ordering::SeqCst);
                }
            });

            return Ok(None);
        } else if action_id == ACTION_STREAM_INPUT {
            let req: ShellStreamInput = bincode::deserialize(payload)?;
            let sessions = self.active_sessions.lock().await;
            if let Some(tx) = sessions.get(&req.session_id) {
                let _ = tx.send(req.data);
            }
            return Ok(None);
        }

        Ok(None)
    }
}

// ==========================================
// POSIX TO POWERSHELL TRANSLATION UTILITIES
// ==========================================

fn has_command(name: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        let cmd_name = if name.ends_with(".exe") {
            name.to_string()
        } else {
            format!("{}.exe", name)
        };
        std::process::Command::new(&cmd_name)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .is_ok()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = name;
        true
    }
}

fn split_quoted(s: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_double_quote = false;
    let mut in_single_quote = false;
    let mut chars = s.chars().peekable();
    
    while let Some(c) = chars.next() {
        if c == '"' && !in_single_quote {
            in_double_quote = !in_double_quote;
        } else if c == '\'' && !in_double_quote {
            in_single_quote = !in_single_quote;
        } else if c.is_whitespace() && !in_double_quote && !in_single_quote {
            if !current.is_empty() {
                tokens.push(current);
                current = String::new();
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

pub fn translate_posix_to_powershell(cmd_line: &str) -> String {
    if cmd_line.trim().is_empty() {
        return cmd_line.to_string();
    }
    
    let parts: Vec<&str> = cmd_line.split('|').collect();
    let mut translated_parts = Vec::new();
    
    for part in parts {
        let trimmed = part.trim();
        let mut tokens = split_quoted(trimmed);
        
        if tokens.is_empty() {
            translated_parts.push(part.to_string());
            continue;
        }
        
        let cmd = tokens[0].clone();
        match cmd.as_str() {
            "ls" => {
                let mut has_force = false;
                let mut filtered_tokens = Vec::new();
                filtered_tokens.push("Get-ChildItem".to_string());
                for token in tokens.iter().skip(1) {
                    if token.starts_with('-') && !token.starts_with("--") {
                        let flags = &token[1..];
                        if flags.contains('a') {
                            has_force = true;
                        }
                    } else {
                        filtered_tokens.push(token.clone());
                    }
                }
                if has_force {
                    filtered_tokens.push("-Force".to_string());
                }
                tokens = filtered_tokens;
            }
            "pwd" => {
                tokens = vec!["Get-Location".to_string()];
            }
            "clear" => {
                tokens = vec!["Clear-Host".to_string()];
            }
            "cat" => {
                tokens[0] = "Get-Content".to_string();
            }
            "touch" => {
                if tokens.len() > 1 {
                    let mut new_tokens = vec![
                        "New-Item".to_string(),
                        "-ItemType".to_string(),
                        "File".to_string(),
                        "-Force".to_string(),
                    ];
                    for file in tokens.iter().skip(1) {
                        new_tokens.push(file.clone());
                    }
                    tokens = new_tokens;
                }
            }
            "rm" => {
                let mut recurse = false;
                let mut force = false;
                let mut paths = Vec::new();
                for token in tokens.iter().skip(1) {
                    if token.starts_with('-') && !token.starts_with("--") {
                        let flags = &token[1..];
                        if flags.contains('r') || flags.contains('R') {
                            recurse = true;
                        }
                        if flags.contains('f') {
                            force = true;
                        }
                    } else {
                        paths.push(token.clone());
                    }
                }
                let mut new_tokens = vec!["Remove-Item".to_string()];
                if recurse {
                    new_tokens.push("-Recurse".to_string());
                }
                if force {
                    new_tokens.push("-Force".to_string());
                }
                new_tokens.extend(paths);
                tokens = new_tokens;
            }
            "mkdir" => {
                let mut force = false;
                let mut paths = Vec::new();
                for token in tokens.iter().skip(1) {
                    if token == "-p" || token == "--parents" {
                        force = true;
                    } else if token.starts_with('-') {
                        // ignore other flags
                    } else {
                        paths.push(token.clone());
                    }
                }
                let mut new_tokens = vec![
                    "New-Item".to_string(),
                    "-ItemType".to_string(),
                    "Directory".to_string(),
                ];
                if force {
                    new_tokens.push("-Force".to_string());
                }
                new_tokens.extend(paths);
                tokens = new_tokens;
            }
            "cp" => {
                let mut recurse = false;
                let mut paths = Vec::new();
                for token in tokens.iter().skip(1) {
                    if token.starts_with('-') && !token.starts_with("--") {
                        let flags = &token[1..];
                        if flags.contains('r') || flags.contains('R') {
                            recurse = true;
                        }
                    } else {
                        paths.push(token.clone());
                    }
                }
                let mut new_tokens = vec!["Copy-Item".to_string(), "-Force".to_string()];
                if recurse {
                    new_tokens.push("-Recurse".to_string());
                }
                new_tokens.extend(paths);
                tokens = new_tokens;
            }
            "mv" => {
                let mut paths = Vec::new();
                for token in tokens.iter().skip(1) {
                    if !token.starts_with('-') {
                        paths.push(token.clone());
                    }
                }
                let mut new_tokens = vec!["Move-Item".to_string(), "-Force".to_string()];
                new_tokens.extend(paths);
                tokens = new_tokens;
            }
            "grep" => {
                let mut pattern = String::new();
                let mut files = Vec::new();
                for token in tokens.iter().skip(1) {
                    if token.starts_with('-') {
                        // ignore flags
                    } else if pattern.is_empty() {
                        pattern = token.clone();
                    } else {
                        files.push(token.clone());
                    }
                }
                let mut new_tokens = vec!["Select-String".to_string(), "-Pattern".to_string(), pattern];
                if !files.is_empty() {
                    new_tokens.push("-Path".to_string());
                    new_tokens.extend(files);
                }
                tokens = new_tokens;
            }
            "ifconfig" | "ip" => {
                tokens = vec!["ipconfig".to_string()];
            }
            "uname" => {
                let has_a = tokens.iter().any(|t| t == "-a" || t == "--all");
                if has_a {
                    tokens = vec![
                        "Write-Host".to_string(),
                        "\"Linux cumster 5.15.0-generic #1 SMP Windows Emulated x86_64\"".to_string(),
                        ";".to_string(),
                        "[System.Environment]::OSVersion".to_string(),
                    ];
                } else {
                    tokens = vec!["[System.Environment]::OSVersion.Platform".to_string()];
                }
            }
            "df" => {
                tokens = vec!["Get-Volume".to_string()];
            }
            "free" => {
                tokens = vec![
                    "Get-CimInstance".to_string(),
                    "-ClassName".to_string(),
                    "Win32_OperatingSystem".to_string(),
                    "|".to_string(),
                    "Select-Object".to_string(),
                    "TotalVisibleMemorySize,".to_string(),
                    "FreePhysicalMemory".to_string(),
                ];
            }
            "ps" => {
                tokens = vec!["Get-Process".to_string()];
            }
            "kill" => {
                let mut force = false;
                let mut pids = Vec::new();
                for token in tokens.iter().skip(1) {
                    if token == "-9" || token == "-KILL" {
                        force = true;
                    } else if token.starts_with('-') {
                        // ignore other signals
                    } else {
                        pids.push(token.clone());
                    }
                }
                let mut new_tokens = vec!["Stop-Process".to_string()];
                if force {
                    new_tokens.push("-Force".to_string());
                }
                for pid in pids {
                    new_tokens.push("-Id".to_string());
                    new_tokens.push(pid);
                }
                tokens = new_tokens;
            }
            "ping" => {
                let mut count = String::new();
                let mut host = String::new();
                let mut skip_next = false;
                for (i, token) in tokens.iter().enumerate().skip(1) {
                    if skip_next {
                        skip_next = false;
                        continue;
                    }
                    if token == "-c" {
                        if let Some(c) = tokens.get(i + 1) {
                            count = c.clone();
                            skip_next = true;
                        }
                    } else if token.starts_with('-') {
                        // ignore other flags
                    } else {
                        host = token.clone();
                    }
                }
                let mut new_tokens = vec!["ping".to_string()];
                if !count.is_empty() {
                    new_tokens.push("-n".to_string());
                    new_tokens.push(count);
                }
                if !host.is_empty() {
                    new_tokens.push(host);
                }
                tokens = new_tokens;
            }
            "tail" => {
                let mut lines = "10".to_string();
                let mut file = String::new();
                let mut skip_next = false;
                for (i, token) in tokens.iter().enumerate().skip(1) {
                    if skip_next {
                        skip_next = false;
                        continue;
                    }
                    if token == "-n" {
                        if let Some(l) = tokens.get(i + 1) {
                            lines = l.clone();
                            skip_next = true;
                        }
                    } else if token.starts_with('-') {
                        // ignore other flags
                    } else {
                        file = token.clone();
                    }
                }
                let mut new_tokens = vec!["Get-Content".to_string(), "-Tail".to_string(), lines];
                if !file.is_empty() {
                    new_tokens.push(file);
                }
                tokens = new_tokens;
            }
            "head" => {
                let mut lines = "10".to_string();
                let mut file = String::new();
                let mut skip_next = false;
                for (i, token) in tokens.iter().enumerate().skip(1) {
                    if skip_next {
                        skip_next = false;
                        continue;
                    }
                    if token == "-n" {
                        if let Some(l) = tokens.get(i + 1) {
                            lines = l.clone();
                            skip_next = true;
                        }
                    } else if token.starts_with('-') {
                        // ignore other flags
                    } else {
                        file = token.clone();
                    }
                }
                let mut new_tokens = vec!["Get-Content".to_string(), "-TotalCount".to_string(), lines];
                if !file.is_empty() {
                    new_tokens.push(file);
                }
                tokens = new_tokens;
            }
            "export" => {
                if tokens.len() > 1 {
                    let eq_part = tokens[1..].join(" ");
                    if let Some(idx) = eq_part.find('=') {
                        let (var, val) = eq_part.split_at(idx);
                        let val_clean = val.trim_start_matches('=');
                        tokens = vec![format!("$env:{} = \"{}\"", var.trim(), val_clean)];
                    }
                }
            }
            "printenv" => {
                tokens = vec!["Get-ChildItem".to_string(), "Env:".to_string()];
            }
            _ => {}
        }
        
        let reassembled = tokens.join(" ");
        translated_parts.push(reassembled);
    }
    
    let result = translated_parts.join(" | ");
    
    if cmd_line.ends_with('\n') {
        format!("{}\n", result.trim_end_matches('\n'))
    } else {
        result
    }
}
