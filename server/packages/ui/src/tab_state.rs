use dioxus::prelude::*;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tab {
    pub id: String,
    pub title: String,
    pub tab_type: String, // "dashboard", "clients", "builder", "settings", "shell", etc.
    pub client_hwid: Option<String>,
    pub client_username: Option<String>,
    pub client_hostname: Option<String>,
}

#[derive(Clone, Copy)]
pub struct TabState {
    pub active_tab: Signal<String>,
    pub tabs: Signal<Vec<Tab>>,
}

impl TabState {
    pub fn new() -> Self {
        Self {
            active_tab: use_signal(|| "dashboard".to_string()),
            tabs: use_signal(|| vec![]),
        }
    }

    pub fn open_tab(&self, tab: Tab) {
        let mut tabs_ref = self.tabs;
        let is_main_page = matches!(tab.tab_type.as_str(), "dashboard" | "clients" | "builder" | "settings");
        if !is_main_page {
            let exists = tabs_ref.read().iter().any(|t| t.id == tab.id);
            if !exists {
                tabs_ref.write().push(tab.clone());
            }
        }
        let mut active_ref = self.active_tab;
        active_ref.set(tab.id);
    }

    pub fn close_tab(&self, tab_id: &str) {
        let mut tabs_ref = self.tabs;
        let active = self.active_tab.read().clone();
        
        let index = tabs_ref.read().iter().position(|t| t.id == tab_id);
        if let Some(idx) = index {
            tabs_ref.write().remove(idx);
        }
        
        if tabs_ref.read().is_empty() {
            let mut active_ref = self.active_tab;
            active_ref.set("dashboard".to_string());
        } else if active == tab_id {
            // Find a new tab to focus
            let new_active = tabs_ref.read().first().unwrap().id.clone();
            let mut active_ref = self.active_tab;
            active_ref.set(new_active);
        }
    }
    
    pub fn open_client_tool(&self, client_id: &str, username: &str, hostname: &str, tool_type: &str) {
        let tab_id = format!("{}-{}", tool_type, client_id);
        let display_name = format!("{}@{}", username, hostname);
        let title = match tool_type {
            "remotedesktop" => format!("RDP: {}", display_name),
            "shell" => format!("Shell: {}", display_name),
            "filemanager" => format!("Files: {}", display_name),
            "webcam" => format!("Cam: {}", display_name),
            "audio" => format!("Audio: {}", display_name),
            "keylogger" => format!("Keys: {}", display_name),
            "registry" => format!("Reg: {}", display_name),
            "avnc" => format!("AVNC: {}", display_name),
            "taskmanager" => format!("Tasks: {}", display_name),
            "envmanager" => format!("Env: {}", display_name),
            "clipboard" => format!("Clip: {}", display_name),
            "notes" => format!("Notes: {}", display_name),
            "openurl" => format!("URL: {}", display_name),
            "windowwatcher" => format!("Win: {}", display_name),
            "recovery" => format!("Rec: {}", display_name),
            _ => tool_type.to_string(),
        };
        self.open_tab(Tab {
            id: tab_id,
            title,
            tab_type: tool_type.to_string(),
            client_hwid: Some(client_id.to_string()),
            client_username: Some(username.to_string()),
            client_hostname: Some(hostname.to_string()),
        });
    }
}

use std::sync::Mutex;
use std::sync::OnceLock;

static TABS_TO_REOPEN: OnceLock<Mutex<Vec<Tab>>> = OnceLock::new();

pub fn request_reopen_tab(tab: Tab) {
    let mutex = TABS_TO_REOPEN.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut list) = mutex.lock() {
        if !list.iter().any(|t| t.id == tab.id) {
            list.push(tab);
        }
    }
}

pub fn take_tabs_to_reopen() -> Vec<Tab> {
    if let Some(mutex) = TABS_TO_REOPEN.get() {
        if let Ok(mut list) = mutex.lock() {
            return std::mem::take(&mut *list);
        }
    }
    Vec::new()
}

