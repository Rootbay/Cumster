use crate::auth_state::AuthState;
use crate::routes::Route;
use dioxus::prelude::*;
use shared::models::auth::{LoginRequest, LoginResponse};
use crate::views::PremiumStyles;

pub const LOGIN_CSS: Asset = asset!("/assets/login.css");
pub const LOGO_PNG: Asset = asset!("/assets/logo.png");

#[component]
pub fn Login() -> Element {
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error_msg = use_signal(|| None::<String>);
    let mut is_loading = use_signal(|| false);
    let mut auth = use_context::<AuthState>();
    let nav = use_navigator();

    use_future(move || async move {
        auth.restore_session().await;
    });

    use_effect(move || {
        if auth.is_authenticated() {
            nav.push(Route::Dashboard {});
        }
    });

    if !*auth.checked_persistence.read() {
        return rsx! {
            div { style: "display: flex; height: 100vh; width: 100vw; align-items: center; justify-content: center; background: #0b0f19; color: #d97706; font-family: sans-serif; font-size: 1.2rem; font-weight: 500; flex-direction: column; gap: 1rem;",
                div { style: "width: 40px; height: 40px; border: 4px solid rgba(217, 119, 6, 0.22); border-top-color: #d97706; border-radius: 50%; animation: spin 1s linear infinite;" }
                "Restoring session..."
                style { "@keyframes spin {{ to {{ transform: rotate(360deg); }} }}" }
            }
        };
    }

    let mut do_login = move || {
        if is_loading() {
            return;
        }
        let user = username().trim().to_string();
        let pass = password().trim().to_string();

        if user.is_empty() || pass.is_empty() {
            error_msg.set(Some("Please enter username and password".into()));
            return;
        }
        is_loading.set(true);
        error_msg.set(None);

        spawn(async move {
            let api_url = AuthState::api_url();
            let req = LoginRequest {
                username: user,
                password: pass,
            };

            match reqwest::Client::new()
                .post(format!("{}/api/auth/login", api_url))
                .json(&req)
                .send()
                .await
            {
                Ok(resp) => {
                    if resp.status().is_success() {
                        if let Ok(login_resp) = resp.json::<LoginResponse>().await {
                            let token_val = login_resp.token.clone();
                            auth.token.set(Some(login_resp.token));
                            auth.operator.set(Some(login_resp.operator));
                            #[cfg(not(target_arch = "wasm32"))]
                            AuthState::set_secure_token(&token_val);
                            let js =
                                format!("localStorage.setItem('cumster_token', '{}');", token_val);
                            let _ = document::eval(&js).await;
                            nav.push(Route::Dashboard {});
                        } else {
                            error_msg.set(Some("Failed to parse server response".into()));
                        }
                    } else {
                        error_msg.set(Some("Invalid credentials".into()));
                    }
                }
                Err(_) => {
                    error_msg.set(Some("Cannot connect to API server".into()));
                }
            }
            is_loading.set(false);
        });
    };

    let handle_keydown = move |e: Event<KeyboardData>| {
        if e.key() == Key::Enter {
            do_login();
        }
    };

    rsx! {
        PremiumStyles {}
        document::Link { rel: "stylesheet", href: LOGIN_CSS }
        div { class: "login-backdrop",
            div { class: "login-card glass",
                // Logo / Branding
                div {
                    class: "login-brand",
                    style: "display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px;",
                    img {
                        src: LOGO_PNG,
                        style: "width: 90px; height: 90px; object-fit: contain; margin-bottom: 0.25rem;",
                    }
                    h1 { "Cumster" }
                    p { "Command & Control" }
                }

                // Error banner
                if let Some(err) = error_msg() {
                    div { class: "login-error",
                        svg {
                            width: "16",
                            height: "16",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            circle { cx: "12", cy: "12", r: "10" }
                            line {
                                x1: "12",
                                y1: "8",
                                x2: "12",
                                y2: "12",
                            }
                            line {
                                x1: "12",
                                y1: "16",
                                x2: "12.01",
                                y2: "16",
                            }
                        }
                        span { "{err}" }
                    }
                }

                // Form
                div { class: "login-form",
                    div { class: "login-field",
                        label { "Username" }
                        input {
                            r#type: "text",
                            placeholder: "admin",
                            value: "{username}",
                            disabled: is_loading(),
                            oninput: move |e| username.set(e.value()),
                            onkeydown: handle_keydown,
                        }
                    }
                    div { class: "login-field",
                        label { "Password" }
                        input {
                            r#type: "password",
                            placeholder: "••••••••",
                            value: "{password}",
                            disabled: is_loading(),
                            oninput: move |e| password.set(e.value()),
                            onkeydown: handle_keydown,
                        }
                    }
                    button {
                        class: "login-btn",
                        disabled: is_loading(),
                        onclick: move |_| do_login(),
                        if is_loading() {
                            "Authenticating..."
                        } else {
                            "Sign In"
                        }
                    }
                }

                // Footer hint
                div {
                    class: "login-footer",
                    style: "cursor: pointer; user-select: none;",
                    title: "Click to auto-fill",
                    onclick: move |_| {
                        username.set("admin".to_string());
                        password.set("changeme".to_string());
                    },
                    "Default credentials: admin / changeme"
                }
            }
        }
    }
}
