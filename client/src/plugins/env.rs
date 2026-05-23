use crate::plugins::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use shared::models::env::{EnvRequest, EnvResponse};
use shared::protocol::command::ACTION_ENV;

pub struct EnvPlugin;

impl Default for EnvPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl EnvPlugin {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    async fn handle_request(&self, req: EnvRequest) -> Result<EnvResponse> {
        match req {
            EnvRequest::GetEnv => {
                let mut vars = Vec::new();
                for (k, v) in std::env::vars() {
                    vars.push((k, v));
                }
                vars.sort_by(|a, b| a.0.cmp(&b.0));
                Ok(EnvResponse::EnvList(vars))
            }
            EnvRequest::SetEnv { key, value } => {
                unsafe {
                    std::env::set_var(&key, &value);
                }
                Ok(EnvResponse::Success {
                    message: format!("Environment variable '{}' set successfully", key),
                })
            }
            EnvRequest::RemoveEnv { key } => {
                unsafe {
                    std::env::remove_var(&key);
                }
                Ok(EnvResponse::Success {
                    message: format!("Environment variable '{}' removed successfully", key),
                })
            }
        }
    }
}

#[async_trait]
impl Plugin for EnvPlugin {
    fn id(&self) -> u16 {
        12
    }

    fn name(&self) -> &'static str {
        "env"
    }

    async fn handle_message(&self, action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if action_id == ACTION_ENV {
            match bincode::deserialize::<EnvRequest>(payload) {
                Ok(req) => {
                    let response = self.handle_request(req).await?;
                    let encoded = bincode::serialize(&response)?;
                    Ok(Some(encoded))
                }
                Err(e) => {
                    tracing::error!("Failed to parse EnvRequest: {}", e);
                    let resp = EnvResponse::Error(e.to_string());
                    Ok(Some(bincode::serialize(&resp)?))
                }
            }
        } else {
            Ok(None)
        }
    }
}
