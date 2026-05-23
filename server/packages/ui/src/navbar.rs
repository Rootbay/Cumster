use dioxus::prelude::*;

const NAVBAR_CSS: Asset = asset!("/assets/styling/navbar.css");
const LOGO_PNG: Asset = asset!("/assets/logo.png");

#[component]
pub fn Navbar(children: Element) -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: NAVBAR_CSS }

        div {
            id: "navbar",
            style: "display: flex; flex-direction: column; align-items: flex-start; justify-content: flex-start; padding: 2.5rem 1.5rem; margin: 1.5rem 0 1.5rem 1.5rem; width: 280px; height: calc(100vh - 3rem); position: sticky; top: 1.5rem; background: rgba(28, 25, 23, 0.82); backdrop-filter: blur(18px); -webkit-backdrop-filter: blur(18px); border: 1px solid rgba(168, 162, 158, 0.14); border-top: 1px solid rgba(214, 211, 209, 0.18); border-left: 1px solid rgba(214, 211, 209, 0.08); box-shadow: 0 18px 42px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(214, 211, 209, 0.08); border-radius: 14px; flex-shrink: 0;",
            div { 
                class: "nav-brand", 
                style: "display: flex; align-items: center; gap: 10px; font-size: 1.75rem; font-weight: 800; color: #f4f1ea; margin-bottom: 3rem; padding-left: 0.5rem; font-family: 'Inter', sans-serif;",
                img {
                    src: LOGO_PNG,
                    style: "width: 32px; height: 32px; object-fit: contain;"
                }
                span { "Cumster" }
            }
            div {
                class: "nav-links",
                style: "display: flex; flex-direction: column; width: 100%; gap: 0.5rem;",
                {children}
            }
        }
    }
}
