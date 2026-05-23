use dioxus::prelude::*;
// Import the server function you intend to call
// use crate::server_functions::send_command;

/// A template component representing a single Bot in the dashboard UI.
#[component]
pub fn BotRow(bot_id: String, os: String, ping_ms: u32) -> Element {
    // UI Local State
    let mut command_status = use_signal(|| String::new());
    let mut is_loading = use_signal(|| false);

    rsx! {
        div {
            class: "flex flex-row items-center justify-between p-4 bg-gray-800 rounded-lg shadow",
            
            // Bot Info
            div { class: "flex flex-col text-white",
                span { class: "font-bold text-lg", "{bot_id}" }
                span { class: "text-sm text-gray-400", "OS: {os} | Ping: {ping_ms}ms" }
            }

            // Action Button
            button {
                class: "px-4 py-2 bg-blue-600 hover:bg-blue-500 text-white font-semibold rounded disabled:opacity-50",
                disabled: is_loading(),
                onclick: move |_| {
                    let id = bot_id.clone();
                    
                    // Spawn an async coroutine to call the backend server function
                    spawn(async move {
                        is_loading.set(true);
                        
                        // Example server function call:
                        // match send_command(id, "sysinfo".into(), "{}".into()).await {
                        //     Ok(msg) => command_status.set(msg),
                        //     Err(e) => command_status.set(format!("Error: {}", e)),
                        // }
                        
                        command_status.set("Ping requested!".into());
                        is_loading.set(false);
                    });
                },
                "Ping Bot"
            }
            
            // Status feedback
            if !command_status().is_empty() {
                div { class: "text-sm text-green-400 ml-4", "{command_status}" }
            }
        }
    }
}
