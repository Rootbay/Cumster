use dioxus::prelude::*;
use crate::views::*;
use crate::components::layout::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[route("/popout/:tab_type/:hwid/:username/:hostname")]
    Popout { tab_type: String, hwid: String, username: String, hostname: String },

    #[redirect("/login", || Route::Login {})]
    #[route("/")]
    Login {},

    #[layout(DashboardLayout)]
    #[route("/dashboard")]
    Dashboard {},
    
    #[route("/clients")]
    Clients {},
    
    #[route("/builder")]
    Builder {},
    
    #[route("/settings")]
    Settings {},
}
