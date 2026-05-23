use super::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use shared::models::misc::OpenUrlRequest;
use shared::protocol::command::ACTION_OPEN_URL;

pub struct MiscPlugin;

impl Default for MiscPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl MiscPlugin {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Plugin for MiscPlugin {
    fn id(&self) -> u16 {
        10
    }

    fn name(&self) -> &'static str {
        "misc"
    }

    async fn handle_message(&self, action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if action_id == ACTION_OPEN_URL {
            let req: OpenUrlRequest = bincode::deserialize(payload)?;
            tracing::info!(
                "Received Open URL request: url={}, browser={}",
                req.url,
                req.browser
            );

            let browser_exe = match req.browser.to_lowercase().as_str() {
                "chrome" => Some("chrome.exe"),
                "edge" => Some("msedge.exe"),
                "firefox" => Some("firefox.exe"),
                "brave" => Some("brave.exe"),
                _ => None,
            };

            if let Some(exe) = browser_exe {
                let _ = std::process::Command::new(exe).arg(&req.url).spawn();
            } else {
                // Default browser association launch
                #[cfg(windows)]
                {
                    let _ = std::process::Command::new("cmd")
                        .args(&["/c", "start", "", &req.url])
                        .spawn();
                }
                #[cfg(not(windows))]
                {
                    let _ = std::process::Command::new("xdg-open").arg(&req.url).spawn();
                }
            }
        }
        Ok(None)
    }
}
