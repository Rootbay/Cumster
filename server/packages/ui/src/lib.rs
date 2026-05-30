//! This crate contains all shared UI for the workspace.

mod navbar;
pub use navbar::Navbar;

pub mod auth_state;
pub mod tab_state;
pub mod components;
pub mod routes;
pub mod views;
pub use views::Hero;

pub async fn sleep(duration: std::time::Duration) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::time::sleep(duration).await;
    }
    #[cfg(target_arch = "wasm32")]
    {
        gloo_timers::future::sleep(duration).await;
    }
}
