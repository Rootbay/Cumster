use anyhow::Result;
use async_trait::async_trait;
use clroxide::clr::Clr;
use serde::Deserialize;

use super::Plugin;

#[derive(Deserialize)]
pub struct ExecuteAssemblyRequest {
    pub assembly_bytes: Vec<u8>,
    pub args: Vec<String>,
}

pub struct AssemblyPlugin;

impl Default for AssemblyPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl AssemblyPlugin {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Plugin for AssemblyPlugin {
    fn id(&self) -> u16 {
        17 // Next available ID
    }

    fn name(&self) -> &'static str {
        "assembly"
    }

    async fn handle_message(&self, action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        match action_id {
            // ACTION: Execute Assembly
            0 => {
                let req: ExecuteAssemblyRequest = bincode::deserialize(payload)?;
                tracing::info!(
                    "Executing .NET Assembly in-memory (size: {} bytes)",
                    req.assembly_bytes.len()
                );

                // Instantiate the CLR in the current process
                let mut clr = Clr::new(req.assembly_bytes, req.args).map_err(|e| anyhow::anyhow!("CLR Init failed: {}", e))?;
                
                // Load and execute the assembly bytes, redirecting stdout
                let output = clr.run().map_err(|e| anyhow::anyhow!("CLR Run failed: {}", e))?;
                
                tracing::info!("Assembly execution completed. Output length: {}", output.len());
                Ok(Some(output.into_bytes()))
            }
            _ => {
                tracing::warn!("Unknown action ID {} for Assembly plugin", action_id);
                Ok(None)
            }
        }
    }
}
