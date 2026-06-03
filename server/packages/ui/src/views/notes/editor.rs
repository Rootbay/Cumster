use dioxus::prelude::*;
use lucide_dioxus::{Clipboard, Download};

#[component]
pub fn TextEditor(
    loading: bool,
    notes_text: Signal<String>,
    on_copy: EventHandler<()>,
    on_download: EventHandler<()>,
) -> Element {
    // Calculate characters and words
    let char_count = notes_text().chars().count();
    let word_count = notes_text().split_whitespace().count();

    rsx! {
        // Editor / Content Area
        if loading {
            div { style: "flex: 1; display: flex; align-items: center; justify-content: center; color: #d97706; font-size: 0.95rem; font-weight: 500;",
                "Fetching note content..."
            }
        } else {
            textarea {
                class: "premium-input",
                style: "flex: 1; width: 100%; padding: 1rem; font-size: 0.95rem; line-height: 1.5; resize: none; border-radius: 12px !important;",
                placeholder: "Start typing details, credentials, or custom information about this client here...",
                value: "{notes_text}",
                oninput: move |e| {
                    let mut notes_text = notes_text;
                    notes_text.set(e.value().clone());
                },
            }
            
            // Utilities Footer
            div { 
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem; margin-top: 0.85rem; border-top: 1px solid rgba(255, 255, 255, 0.05); padding-top: 0.85rem;",
                
                // Text Counters
                span { style: "color: #475569; font-size: 0.78rem; font-weight: 500;",
                    "{char_count} chars  |  {word_count} words"
                }
                
                // Utility Buttons
                div { style: "display: flex; align-items: center; gap: 8px;",
                    button {
                        style: "display: inline-flex; align-items: center; gap: 6px; padding: 0.4rem 0.85rem; border-radius: 6px; background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.05); color: #94a3b8; font-size: 0.8rem; font-weight: 500; cursor: pointer; transition: all 0.15s; hover:background: rgba(255,255,255,0.08); hover:color: #f8fafc;",
                        onclick: move |_| on_copy.call(()),
                        Clipboard { size: 13 }
                        "Copy"
                    }
                    button {
                        style: "display: inline-flex; align-items: center; gap: 6px; padding: 0.4rem 0.85rem; border-radius: 6px; background: #d97706; border: none; color: white; font-size: 0.8rem; font-weight: 500; cursor: pointer; transition: all 0.15s; hover:background: #b45309; box-shadow: 0 4px 6px -1px rgba(2, 132, 199, 0.2);",
                        onclick: move |_| on_download.call(()),
                        Download { size: 13 }
                        "Download Notes"
                    }
                }
            }
        }
    }
}
