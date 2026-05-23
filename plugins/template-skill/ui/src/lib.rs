use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct TemplateSkillWindowProps {
    pub target_id: String,
}

#[component]
pub fn TemplateSkillWindow(props: TemplateSkillWindowProps) -> Element {
    rsx! {
        div {
            class: "template-skill-window p-4 border rounded shadow-lg bg-gray-800 text-white",
            h2 { "Template Skill Control Panel" }
            p { "Controlling Target: {props.target_id}" }
            
            button {
                class: "mt-4 bg-blue-500 hover:bg-blue-700 text-white font-bold py-2 px-4 rounded",
                onclick: move |_| {
                    println!("Sending test command to {}", props.target_id);
                },
                "Execute Test Action"
            }
        }
    }
}

// A simple function returning the component name or menu entry for context menus
#[must_use] 
pub fn get_context_menu_entry() -> &'static str {
    "Open Template Skill"
}
