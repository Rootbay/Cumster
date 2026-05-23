use dioxus::prelude::*;

// Everything required exclusively for the server must be feature-gated
#[cfg(feature = "server")]
use crate::server::state::AppState;
#[cfg(feature = "server")]
use axum::extract::State;

/// This macro generates an API endpoint on the backend, 
/// and a transparent async fetch call on the WASM frontend.
#[server(SendCommand)]
pub async fn send_command(bot_id: String, plugin: String, args: String) -> Result<String, ServerFnError> {
    // --- THIS CODE RUNS ONLY ON THE SERVER ---
    
    // 1. Extract the shared app state from Axum
    let state = extract::<State<std::sync::Arc<AppState>>>().await?;
    
    // 2. Look up the active bot connection
    // let mut bots = state.active_bots.write().await;
    // let bot = bots.get_mut(&bot_id).ok_or_else(|| ServerFnError::new("Bot offline"))?;
    
    // 3. Dispatch the command over the network stream
    // bot.send(plugin, args).await?;
    
    // 4. Return success back to the Dioxus frontend
    Ok(format!("Successfully dispatched command to {}", bot_id))
}
