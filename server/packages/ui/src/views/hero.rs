use dioxus::prelude::*;

#[component]
pub fn Hero() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 3rem; text-align: center; background: radial-gradient(circle, rgba(217,119,6,0.1) 0%, rgba(0,0,0,0) 70%); border-radius: 16px; margin: 2rem;",
            h1 { style: "font-size: 2.5rem; font-weight: 800; color: #f8fafc; margin-bottom: 1rem; letter-spacing: -0.03em;",
                "Cumster Mobile"
            }
            p { style: "font-size: 1.1rem; color: #94a3b8; max-width: 500px; line-height: 1.6;",
                "Manage your agents and operations on the go with this beautifully designed mobile dashboard interface."
            }
        }
    }
}
