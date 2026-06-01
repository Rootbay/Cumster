use super::*;
use tokio::sync::mpsc;
use shared::protocol::response::ClientResponse;
use async_trait::async_trait;
use anyhow::Result;

struct DummyPlugin {
    id: u16,
}

#[async_trait]
impl Plugin for DummyPlugin {
    fn id(&self) -> u16 {
        self.id
    }

    fn name(&self) -> &'static str {
        "dummy"
    }

    async fn handle_message(&self, action_id: u16, _payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if action_id == 1 {
            Ok(Some(vec![1, 2, 3]))
        } else {
            Ok(None)
        }
    }
}

#[tokio::test]
async fn test_plugin_dispatch_existing_plugin() {
    let (tx, _rx) = mpsc::channel::<ClientResponse>(10);
    let mut manager = PluginManager::new(tx);
    manager.register(Box::new(DummyPlugin { id: 42 }));

    let result = manager.dispatch(42, 1, &[]).await.unwrap();
    assert_eq!(result, Some(vec![1, 2, 3]));
    
    let result2 = manager.dispatch(42, 2, &[]).await.unwrap();
    assert_eq!(result2, None);
}

#[tokio::test]
async fn test_plugin_dispatch_missing_plugin() {
    let (tx, _rx) = mpsc::channel::<ClientResponse>(10);
    let manager = PluginManager::new(tx);
    
    let result = manager.dispatch(99, 1, &[]).await.unwrap();
    assert_eq!(result, None);
}

#[tokio::test]
async fn test_plugin_dispatch_dynamic_handler() {
    let (tx, _rx) = mpsc::channel::<ClientResponse>(10);
    let manager = PluginManager::new(tx);
    
    extern "C" fn dummy_handler(_action_id: u16, _data: *const u8, _len: usize) {}
    
    {
        let mut handlers = manager.host_state.handlers.write().unwrap();
        handlers.insert(100, dummy_handler);
    }
    
    let result = manager.dispatch(100, 1, &[]).await.unwrap();
    assert_eq!(result, None);
}
