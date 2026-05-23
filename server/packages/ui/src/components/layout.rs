use crate::auth_state::AuthState;
use crate::routes::Route;
use crate::Navbar;
use dioxus::prelude::*;

use crate::views::PremiumStyles;

#[component]
pub fn DashboardLayout() -> Element {
    let auth = use_context::<AuthState>();
    let nav = use_navigator();

    use_future(move || async move {
        auth.restore_session().await;
    });

    if !*auth.checked_persistence.read() {
        return rsx! {
            div { style: "display: flex; height: 100vh; width: 100vw; align-items: center; justify-content: center; background: #0b0f19; color: #d97706; font-family: sans-serif; font-size: 1.2rem; font-weight: 500; flex-direction: column; gap: 1rem;",
                div { style: "width: 40px; height: 40px; border: 4px solid rgba(217, 119, 6, 0.22); border-top-color: #d97706; border-radius: 50%; animation: spin 1s linear infinite;" }
                "Restoring session..."
                style {
                    "@keyframes spin {{ to {{ transform: rotate(360deg); }} }}"
                }
            }
        };
    }

    if !auth.is_authenticated() {
        nav.push(Route::Login {});
        return rsx! {
            div { "Redirecting to login..." }
        };
    }

    let current_route = use_route::<Route>();

    rsx! {
        PremiumStyles {}
        div { style: "display: flex; flex-direction: row; min-height: 100vh; width: 100vw;",
            Navbar {
                NavLink { to: Route::Dashboard {}, active: current_route == Route::Dashboard {}, "Dashboard" }
                NavLink { to: Route::Clients {}, active: current_route == Route::Clients {}, "Clients" }
                NavLink { to: Route::Builder {}, active: current_route == Route::Builder {}, "Builder" }
                NavLink { to: Route::Settings {}, active: current_route == Route::Settings {}, "Settings" }
            }

            div { style: "flex: 1; height: 100vh; overflow-y: auto; padding-left: 1.5rem; padding-right: 1.5rem;",
                Outlet::<Route> {}
            }
        }
    }
}

#[component]
fn NavLink(to: Route, active: bool, children: Element) -> Element {
    let base_style = "display: flex; align-items: center; width: 100%; padding: 1rem 1.5rem; border-radius: 16px; text-decoration: none; font-weight: 500; font-size: 1.05rem; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1); position: relative; font-family: 'Inter', sans-serif; box-sizing: border-box;";
    let style = if active {
        format!("{base_style} color: #f4f1ea; background: rgba(217, 119, 6, 0.18); border: 1px solid rgba(217, 119, 6, 0.35); box-shadow: inset 0 1px 0 rgba(214, 211, 209, 0.08);")
    } else {
        format!("{base_style} color: #94a3b8; background: transparent; border: 1px solid transparent;")
    };

    rsx! {
        Link {
            to: to,
            style: "text-decoration: none; color: inherit; border: none; outline: none; background: transparent; width: 100%; display: block;",
            class: if active { "active" } else { "" },
            div {
                style: "{style}",
                {children}
            }
        }
    }
}
