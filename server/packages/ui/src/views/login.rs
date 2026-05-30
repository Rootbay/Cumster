use crate::auth_state::AuthState;
use crate::routes::Route;
use dioxus::prelude::*;
use shared::models::auth::{LoginRequest, LoginResponse};
#[allow(unused_imports)]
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
            div { style: "display: flex; height: 100vh; width: 100vw; align-items: center; justify-content: center; background: #0a0b0e; color: #d97706; font-family: 'Inter', sans-serif; font-size: 1rem; font-weight: 500; flex-direction: column; gap: 1rem;",
                // Premium Glowing Spinner (24px)
                div {
                    style: "position: relative; width: 24px; height: 24px; display: flex; align-items: center; justify-content: center;",
                    div {
                        style: "position: absolute; width: 100%; height: 100%; border: 2px solid rgba(217, 119, 6, 0.1); border-top-color: #d97706; border-radius: 50%; animation: premium-spin 0.8s infinite linear; box-shadow: 0 0 8px rgba(217, 119, 6, 0.12);"
                    }
                }
                span {
                    style: "font-size: 11px; font-weight: 700; color: #cbd5e1; letter-spacing: 0.8px; animation: premium-fade 1.5s infinite ease-in-out; text-transform: uppercase; font-family: monospace;",
                    "Restoring Session..."
                }
                style {
                    "
                    @keyframes premium-spin {{
                        0% {{ transform: rotate(0deg); }}
                        100% {{ transform: rotate(360deg); }}
                    }}
                    @keyframes premium-fade {{
                        0%, 100% {{ opacity: 0.4; }}
                        50% {{ opacity: 0.95; }}
                    }}
                    "
                }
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
        script {
            r#"
            document.addEventListener('mousemove', (e) => {{
                const backdrop = document.querySelector('.login-backdrop');
                if (backdrop) {{
                    backdrop.style.setProperty('--mouse-x', e.clientX + 'px');
                    backdrop.style.setProperty('--mouse-y', e.clientY + 'px');
                }}
            }});
            "#
        }
        
        div { class: "login-backdrop",
            div { class: "login-card glass",
                div {
                    class: "login-brand",
                    img {
                        class: "logo-img",
                        src: LOGO_PNG,
                    }
                    h1 { "Cumster" }
                    p { "Command & Control" }
                }

                if let Some(err) = error_msg() {
                    div { class: "login-error",
                        svg {
                            width: "18",
                            height: "18",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2.2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            path { d: "M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" }
                            line { x1: "12", y1: "9", x2: "12", y2: "13" }
                            line { x1: "12", y1: "17", x2: "12.01", y2: "17" }
                        }
                        span { "{err}" }
                    }
                }

                div { class: "login-form",
                    div { class: "login-field",
                        label { "Username" }
                        div { class: "input-wrapper",
                            div { class: "input-icon",
                                svg {
                                    width: "18",
                                    height: "18",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2.2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    path { d: "M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" }
                                    circle { cx: "12", cy: "7", r: "4" }
                                }
                            }
                            input {
                                r#type: "text",
                                placeholder: "admin",
                                value: "{username}",
                                disabled: is_loading(),
                                oninput: move |e| username.set(e.value()),
                                onkeydown: handle_keydown,
                            }
                        }
                    }
                    div { class: "login-field",
                        label { "Password" }
                        div { class: "input-wrapper",
                            div { class: "input-icon",
                                svg {
                                    width: "18",
                                    height: "18",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2.2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    rect { x: "3", y: "11", width: "18", height: "11", rx: "2", ry: "2" }
                                    path { d: "M7 11V7a5 5 0 0 1 10 0v4" }
                                }
                            }
                            input {
                                r#type: "password",
                                placeholder: "••••••••",
                                value: "{password}",
                                disabled: is_loading(),
                                oninput: move |e| password.set(e.value()),
                                onkeydown: handle_keydown,
                            }
                        }
                    }
                    button {
                        class: "login-btn",
                        disabled: is_loading(),
                        onclick: move |_| do_login(),
                        if is_loading() {
                            div { class: "btn-spinner" }
                            span { "Authenticating..." }
                        } else {
                            "Sign In"
                        }
                    }
                }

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
