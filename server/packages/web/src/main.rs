use dioxus::prelude::*;
use ui::routes::Route;
use ui::auth_state::AuthState;
use ui::views::PremiumStyles;

const FAVICON: Asset = asset!("/assets/favicon.ico");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let auth = AuthState::new();
    use_context_provider(|| auth);

    rsx! {
        // Global app resources
        document::Link { rel: "icon", href: FAVICON }
        PremiumStyles {}

        Router::<Route> {}
    }
}
