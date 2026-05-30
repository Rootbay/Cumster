use dioxus::prelude::*;

pub const MAIN_CSS: Asset = asset!("/assets/main.css");
pub const THEMES_CSS: Asset = asset!("/assets/styling/themes.css");
pub const CLIENTS_CSS: Asset = asset!("/assets/styling/clients.css");
pub const CONTROLS_CSS: Asset = asset!("/assets/styling/controls.css");
pub const FORMS_CSS: Asset = asset!("/assets/styling/forms.css");

#[component]
pub fn PremiumStyles() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: THEMES_CSS }
        document::Link { rel: "stylesheet", href: CLIENTS_CSS }
        document::Link { rel: "stylesheet", href: CONTROLS_CSS }
        document::Link { rel: "stylesheet", href: FORMS_CSS }
    }
}

mod builder;
pub use builder::Builder;

pub mod clients;
pub use clients::Clients;

mod dashboard;
pub use dashboard::Dashboard;

mod login;
pub use login::Login;

mod settings;
pub use settings::Settings;

mod shell;
pub use shell::Shell;

mod taskmanager;
pub use taskmanager::TaskManager;

mod webcam;
pub use webcam::Webcam;

pub mod filemanager;
pub use filemanager::FileManager;
pub mod remotedesktop;
pub use remotedesktop::RemoteDesktop;

mod notes;
pub use notes::Notes;

mod options;
pub use options::Options;

mod registry;
pub use registry::RegistryManager;

mod clipboard;
pub use clipboard::ClipboardManager;

mod hero;
pub use hero::Hero;

mod audio;
pub use audio::AudioManager;

mod openurl;
pub use openurl::OpenUrl;

mod chat;
pub use chat::Chat;

mod envmanager;
pub use envmanager::EnvManager;

mod windowwatcher;
pub use windowwatcher::WindowWatcher;

mod recovery;
pub use recovery::Recovery;

mod avnc;
pub use avnc::Avnc;

mod keylogger;
pub use keylogger::Keylogger;

mod popout;
pub use popout::Popout;
