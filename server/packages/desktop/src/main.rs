use dioxus::prelude::*;
use ui::routes::Route;
use ui::auth_state::AuthState;

use ui::views::PremiumStyles;

fn main() {
    // Enable Secure Context for WebCodecs API on the Dioxus WebView2 custom protocol
    std::env::set_var(
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        "--unsafely-treat-insecure-origin-as-secure=http://dioxus.index.html",
    );
    tracing_subscriber::fmt::init();

    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        dioxus::LaunchBuilder::desktop()
            .with_cfg(
                Config::new()
                    .with_disable_drag_drop_handler(false)
                    .with_window(
                        WindowBuilder::new()
                            .with_title("Cumster")
                            .with_inner_size(LogicalSize::new(1200.0, 750.0))
                            .with_always_on_top(false),
                    )
                    .with_custom_head(
                        r#"<script src="https://cdn.tailwindcss.com"></script>"#
                            .to_string(),
                    ),
            )
            .launch(App);
    }

    #[cfg(not(feature = "desktop"))]
    {
        dioxus::launch(App);
    }
}

#[component]
fn App() -> Element {
    let auth = AuthState::new();
    use_context_provider(|| auth);

    let tab_state = ui::tab_state::TabState::new();
    use_context_provider(|| tab_state);

    rsx! {
        PremiumStyles {}
        Router::<Route> {}
    }
}
