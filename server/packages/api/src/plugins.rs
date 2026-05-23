use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use anyhow::Result;
use shared::plugin_traits::ServerPlugin;

/// A registry to route incoming packets to the correct server-side plugin handler.
#[derive(Clone)]
pub struct PluginRegistry {
    plugins: Arc<RwLock<HashMap<u16, Arc<dyn ServerPlugin>>>>,
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginRegistry {
    #[must_use] 
    pub fn new() -> Self {
        Self {
            plugins: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn register(&self, plugin: Arc<dyn ServerPlugin>) {
        let mut map = self.plugins.write().unwrap();
        tracing::info!("Registered server plugin: {} (ID: {})", plugin.name(), plugin.id());
        map.insert(plugin.id(), plugin);
    }

    pub async fn route_packet(&self, client_id: &str, plugin_id: u16, action_id: u16, payload: &[u8]) -> Result<()> {
        let plugin = {
            let map = self.plugins.read().unwrap();
            map.get(&plugin_id).cloned()
        };

        if let Some(plugin) = plugin {
            plugin.handle_packet(client_id, action_id, payload).await
        } else {
            tracing::warn!("No server plugin registered for ID: {}", plugin_id);
            Ok(())
        }
    }
}
