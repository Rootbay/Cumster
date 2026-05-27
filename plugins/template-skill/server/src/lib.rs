use anyhow::Result;
use async_trait::async_trait;
use shared::plugin_traits::ServerPlugin;
use template_skill_shared::TemplateResponse;

pub struct TemplateServerPlugin;

impl Default for TemplateServerPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateServerPlugin {
    #[must_use] 
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl ServerPlugin for TemplateServerPlugin {
    fn id(&self) -> u16 {
        100
    }

    fn name(&self) -> &'static str {
        "template_skill"
    }

    async fn handle_packet(&self, client_id: &str, _action_id: u16, payload: &[u8]) -> Result<()> {
        // Here we could deserialize if it's a specific message from the client.
        // For the template, we'll assume the payload is a TemplateResponse.
        
        match serde_json::from_slice::<TemplateResponse>(payload) {
            Ok(response) => {
                tracing::info!("[Client {}] Template Response: {:?}", client_id, response);
                // In a real application, you'd route this back to the UI or database.
                Ok(())
            }
            Err(e) => {
                tracing::error!("Failed to parse TemplateResponse from client {}: {}", client_id, e);
                Err(anyhow::anyhow!("Deserialization error: {e}"))
            }
        }
    }
}
