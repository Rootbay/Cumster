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

            let (shell_cmd, arg_flag) = match req.shell {
                ShellType::Cmd => ("cmd", "/c"),
                ShellType::Powershell => ("powershell", "-c"),
                ShellType::Bash => ("bash", "-c"),
                ShellType::Sh => ("sh", "-c"),
            };

            let output = Command::new(shell_cmd)
                .arg(arg_flag)
                .arg(&req.command)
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

            let shell_cmd = match req.shell {
                ShellType::Cmd => "cmd",
                ShellType::Powershell => "powershell",
                ShellType::Bash => "bash",
                ShellType::Sh => "sh",
            };

            let mut cmd = Command::new(shell_cmd);
            cmd.stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            if matches!(req.shell, ShellType::Cmd) {
                cmd.arg("/Q");
            } else if matches!(req.shell, ShellType::Powershell) {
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
                while let Some(input) = input_rx.recv().await {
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
                active_sessions_exit.lock().await.remove(&session_id_exit);
                tracing::debug!(
                    "Shell session '{}' removed from active_sessions",
                    session_id_exit
                );

                // Clear the streaming flag. If another plugin (e.g. RemoteDesktop) is still
                // streaming it will overwrite this with `true` on its own cadence; clearing here
                // prevents the connection loop from blocking forever when the shell was the only
                // active streamer.
                streaming_active_exit
                    .shell
                    .store(false, std::sync::atomic::Ordering::SeqCst);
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
