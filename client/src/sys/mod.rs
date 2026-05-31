#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
pub mod clipboard;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "windows")]
pub use self::windows::{gather_info, gather_heartbeat, prewarm_cache, start_window_watcher, SLEEP_PAUSE, get_fallback_country};

#[cfg(target_os = "linux")]
pub use self::linux::{gather_info, gather_heartbeat, prewarm_cache, start_window_watcher, SLEEP_PAUSE, get_fallback_country};

#[cfg(target_os = "macos")]
pub use self::macos::{gather_info, gather_heartbeat, prewarm_cache, start_window_watcher, SLEEP_PAUSE, get_fallback_country};
