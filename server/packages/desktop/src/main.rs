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
                Config::new().with_window(
                    WindowBuilder::new()
                        .with_title("Cumster")
                        .with_inner_size(LogicalSize::new(1200.0, 750.0))
                        .with_always_on_top(false),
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

    rsx! {
        PremiumStyles {}
        Router::<Route> {}
    }
}
