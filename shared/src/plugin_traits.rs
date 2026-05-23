use anyhow::Result;
use async_trait::async_trait;

/// Server-side plugin trait for handling incoming QUIC stream data or HTTP requests.
#[async_trait]
pub trait ServerPlugin: Send + Sync {
    /// The numeric ID of the plugin used for fast routing over the network.
    fn id(&self) -> u16;
    
    /// The name of the plugin, e.g., "sysinfo", "shell"
    fn name(&self) -> &'static str;
    
    /// Handle an incoming packet from a client
    async fn handle_packet(&self, client_id: &str, action_id: u16, payload: &[u8]) -> Result<()>;
}
