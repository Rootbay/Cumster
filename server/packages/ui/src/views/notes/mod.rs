use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use lucide_dioxus::Notebook;

mod ribbon;
mod editor;

pub use ribbon::TemplateRibbon;
pub use editor::TextEditor;

#[component]
pub fn Notes(hwid: String) -> Element {
    let auth = use_context::<AuthState>();
    let tab_state = use_context::<TabState>();
    let display_name = tab_state.tabs.read()
        .iter()
        .find(|t| t.client_hwid.as_deref() == Some(hwid.as_str()))
        .map(|t| {
            let user = t.client_username.as_deref().unwrap_or("Unknown");
            let host = t.client_hostname.as_deref().unwrap_or("Unknown");
            format!("{}@{}", user, host)
        })
        .unwrap_or_else(|| hwid.chars().take(8).collect::<String>());

    let mut notes_text = use_signal(String::new);
    let mut fetched_text = use_signal(String::new);
    let mut loading = use_signal(|| true);
    let mut saved_status = use_signal(String::new);

    // Fetch existing note from API on mount
    let fetch_hwid = hwid.clone();
    use_future(move || {
        let fetch_hwid = fetch_hwid.clone();
        async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client.get(format!("{}/api/clients/{}/notes", api_url, fetch_hwid)).send().await {
                    #[derive(serde::Deserialize)]
                    struct NoteResponse {
                        note: String,
                    }
                    if let Ok(res) = resp.json::<NoteResponse>().await {
                        notes_text.set(res.note.clone());
                        fetched_text.set(res.note);
                        saved_status.set("Saved".to_string());
                    }
                }
            }
            loading.set(false);
        }
    });

    // Auto-save effect
    let save_hwid = hwid.clone();
    use_future(move || {
        let save_hwid = save_hwid.clone();
        async move {
            let current_text = notes_text();
            
            // Skip saving if still loading or if the text hasn't changed from what was fetched
            if loading() || current_text == fetched_text() {
                return;
            }

            // Debounce for 800ms
            crate::sleep(std::time::Duration::from_millis(800)).await;

            saved_status.set("Saving...".to_string());
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                match client
                    .post(format!("{}/api/clients/{}/notes", api_url, save_hwid))
                    .json(&serde_json::json!({ "note": current_text }))
                    .send()
                    .await
                {
                    Ok(resp) if resp.status().is_success() => {
                        fetched_text.set(current_text); // Update fetched state to avoid double-saves
                        saved_status.set("Saved".to_string());
                    }
                    _ => {
                        saved_status.set("Failed to save".to_string());
                    }
                }
            }
        }
    });

    let append_template = move |template: &'static str| {
        let current = notes_text();
        let separator = if current.is_empty() { "" } else { "\n\n" };
        notes_text.set(format!("{}{}{}", current, separator, template));
    };

    let copy_to_clipboard = move |_| {
        let text = notes_text();
        let eval_instance = document::eval(&format!(
            "navigator.clipboard.writeText({:?});",
            text
        ));
        spawn(async move {
            let _ = eval_instance.await;
        });
    };

    let download_notes = move |_| {
        let text = notes_text();
        let js = format!(
            r#"
            const blob = new Blob([{:?}], {{type: 'text/plain'}});
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = 'client_notes.txt';
            a.click();
            URL.revokeObjectURL(url);
            "#,
            text
        );
        let eval_instance = document::eval(&js);
        spawn(async move {
            let _ = eval_instance.await;
        });
    };

    rsx! {
        div { 
            style: "display: flex; flex-direction: column; height: 100%; width: 100%; max-width: 900px; margin: 0 auto; background: transparent; padding: 0; box-sizing: border-box; overflow: hidden; font-family: 'Inter', sans-serif; color: var(--text);",
            
            // Header
            div { 
                style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid rgba(255, 255, 255, 0.05); padding-bottom: 0.85rem; margin-bottom: 0.85rem;",
                div { style: "display: flex; align-items: center; gap: 10px;",
                    span { style: "color: #d97706; display: flex; align-items: center;",
                        Notebook { size: 24 }
                    }
                    div { style: "display: flex; flex-direction: column;",
                        h2 { style: "margin: 0; font-size: 1.15rem; font-weight: 600; color: #f8fafc;",
                            "Client Notes"
                        }
                        span { style: "font-family: monospace; color: #475569; font-size: 0.72rem; margin-top: 1px;",
                            "{display_name}"
                        }
                    }
                }
                
                // Saving Status Cue
                div { style: "display: flex; align-items: center; gap: 8px;",
                    if !saved_status().is_empty() {
                        div { 
                            style: "display: flex; align-items: center; gap: 6px; font-size: 0.8rem; font-weight: 500; padding: 0.25rem 0.65rem; border-radius: 9999px; background: rgba(255,255,255,0.02);",
                            span { 
                                style: format!(
                                    "width: 6px; height: 6px; border-radius: 50%; display: inline-block; {}",
                                    if saved_status() == "Saved" {
                                        "background: #10b981; box-shadow: 0 0 8px #10b981;"
                                    } else if saved_status() == "Saving..." {
                                        "background: #d97706; box-shadow: 0 0 8px #d97706;"
                                    } else {
                                        "background: #f59e0b; box-shadow: 0 0 8px #f59e0b;"
                                    }
                                )
                            }
                            span { 
                                style: if saved_status() == "Saved" {
                                    "color: #10b981;"
                                } else if saved_status() == "Saving..." {
                                    "color: #d97706;"
                                } else {
                                    "color: #f59e0b;"
                                },
                                "{saved_status}"
                            }
                        }
                    }
                }
            }

            // Quick Templates Ribbon
            if !loading() {
                TemplateRibbon {
                    on_append: append_template
                }
            }

            // Editor / Content Area
            TextEditor {
                loading: loading(),
                notes_text,
                on_copy: move |_| copy_to_clipboard(()),
                on_download: move |_| download_notes(())
            }
        }
    }
}
