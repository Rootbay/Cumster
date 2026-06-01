use anyhow::Result;
use async_trait::async_trait;
use ::shared::models::remotedesktop::{RemoteDesktopAction, RemoteDesktopResponse, CaptureBackendPreference};
use ::shared::protocol::response::{ClientResponse, ResponseStatus};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use tokio::sync::mpsc;

use super::Plugin;

pub mod shared;
pub mod bench;
#[cfg(windows)]
pub mod windows;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;



// Re-export shared modules at root level
pub use shared::scale;
pub use shared::yuv;
pub use shared::encoder::UniversalEncoder;
pub use shared::yuv::Yuv420Planes;

#[derive(Debug, Clone, Copy)]
pub enum CaptureSource {
    Monitor(u8),
    Window(usize),
}

struct GridState {
    width: usize,
    height: usize,
    persistent_bgra: Vec<u8>,
    prev_hashes: Vec<u64>,
}

fn hash_block(bgra: &[u8], w: usize, h: usize, bx: usize, by: usize, block_w: usize, block_h: usize) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    let x_start = bx * 64;
    let y_start = by * 64;
    
    for r in 0..block_h {
        let row_offset = (y_start + r) * w * 4 + x_start * 4;
        let row_slice = &bgra[row_offset..row_offset + block_w * 4];
        
        let chunks = row_slice.chunks_exact(8);
        let remainder = chunks.remainder();
        for chunk in chunks {
            let val = u64::from_ne_bytes(chunk.try_into().unwrap());
            hash ^= val;
            hash = hash.wrapping_mul(0x100000001b3u64);
        }
        if !remainder.is_empty() {
            let mut final_bytes = [0u8; 8];
            final_bytes[..remainder.len()].copy_from_slice(remainder);
            let val = u64::from_ne_bytes(final_bytes);
            hash ^= val;
            hash = hash.wrapping_mul(0x100000001b3u64);
        }
    }
    hash
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub fn inject_mouse_input(
    x: f32,
    y: f32,
    button: ::shared::models::remotedesktop::MouseButton,
    action: ::shared::models::remotedesktop::MouseAction,
    target_hwnd_val: usize,
    monitor_left: i32,
    monitor_top: i32,
    monitor_width: i32,
    monitor_height: i32,
) {
    #[cfg(windows)]
    {
        windows::input::inject_mouse_input(
            x, y, button, action, target_hwnd_val,
            monitor_left, monitor_top, monitor_width, monitor_height,
        );
    }
    #[cfg(target_os = "linux")]
    {
        linux::input::inject_mouse_input(
            x, y, button, action, target_hwnd_val,
            monitor_left, monitor_top, monitor_width, monitor_height,
        );
    }
    #[cfg(target_os = "macos")]
    {
        macos::input::inject_mouse_input(
            x, y, button, action, target_hwnd_val,
            monitor_left, monitor_top, monitor_width, monitor_height,
        );
    }
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
pub fn inject_key_input(vk_code: u16, action: ::shared::models::remotedesktop::KeyAction, target_hwnd_val: usize) {
    #[cfg(windows)]
    {
        windows::input::inject_key_input(vk_code, action, target_hwnd_val);
    }
    #[cfg(target_os = "linux")]
    {
        linux::input::inject_key_input(vk_code, action, target_hwnd_val);
    }
    #[cfg(target_os = "macos")]
    {
        macos::input::inject_key_input(vk_code, action, target_hwnd_val);
    }
}

/// Shared state between the plugin handler and the capture thread.
pub struct RemoteDesktopState {
    pub capturing: AtomicBool,
    pub fps: AtomicU8,
    pub quality: AtomicU8,
    pub keyframe_requested: AtomicBool,
    pub sequence: AtomicU64,
    pub target_hwnd: std::sync::atomic::AtomicUsize,
    pub cursor_x: std::sync::atomic::AtomicU32,
    pub cursor_y: std::sync::atomic::AtomicU32,
    pub cursor_visible: AtomicBool,
    pub monitor_left: std::sync::atomic::AtomicI32,
    pub monitor_top: std::sync::atomic::AtomicI32,
    pub monitor_width: std::sync::atomic::AtomicI32,
    pub monitor_height: std::sync::atomic::AtomicI32,
}

pub struct RemoteDesktopPlugin {
    /// Shared state for the capture loop
    state: Arc<RemoteDesktopState>,
    response_tx: mpsc::Sender<ClientResponse>,
    /// Shared flag with `PluginManager` to signal streaming is active
    streaming_active: Arc<crate::plugins::StreamingState>,
}

impl RemoteDesktopPlugin {
    pub fn new(
        response_tx: mpsc::Sender<ClientResponse>,
        streaming_active: Arc<crate::plugins::StreamingState>,
    ) -> Self {
        Self {
            state: Arc::new(RemoteDesktopState {
                capturing: AtomicBool::new(false),
                fps: AtomicU8::new(30),
                quality: AtomicU8::new(23),
                keyframe_requested: AtomicBool::new(false),
                sequence: AtomicU64::new(0),
                target_hwnd: std::sync::atomic::AtomicUsize::new(0),
                cursor_x: std::sync::atomic::AtomicU32::new(0),
                cursor_y: std::sync::atomic::AtomicU32::new(0),
                cursor_visible: AtomicBool::new(false),
                monitor_left: std::sync::atomic::AtomicI32::new(0),
                monitor_top: std::sync::atomic::AtomicI32::new(0),
                monitor_width: std::sync::atomic::AtomicI32::new(0),
                monitor_height: std::sync::atomic::AtomicI32::new(0),
            }),
            response_tx,
            streaming_active,
        }
    }
}

#[async_trait]
impl Plugin for RemoteDesktopPlugin {
    fn id(&self) -> u16 {
        4
    }

    fn name(&self) -> &'static str {
        "remotedesktop"
    }

    async fn handle_message(&self, _action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        let action: RemoteDesktopAction = bincode::deserialize(payload)?;

        match action {
            RemoteDesktopAction::StartCapture {
                fps,
                quality,
                width,
                height,
                monitor_index,
                preferred_backend,
            } => {
                if self.state.capturing.swap(true, Ordering::AcqRel) {
                    tracing::warn!("Remote desktop capture already running, ignoring start");
                    return Ok(None);
                }

                self.state.fps.store(fps.clamp(1, 60), Ordering::Release);
                self.state
                    .quality
                    .store(quality.clamp(0, 51), Ordering::Release);
                self.state.sequence.store(0, Ordering::Relaxed);
                self.state.cursor_visible.store(false, Ordering::Release);
                self.streaming_active.desktop.store(true, Ordering::Release);

                tracing::info!(
                    "Starting remote desktop capture (fps={}, quality={}, preferred_backend={:?})",
                    fps,
                    quality,
                    preferred_backend
                );

                let state = self.state.clone();
                let tx = self.response_tx.clone();
                let streaming_flag = self.streaming_active.clone();

                // Spawn the capture loop on a blocking thread
                std::thread::spawn(move || {
                    if let Err(e) = capture_loop(
                        state,
                        tx,
                        CaptureSource::Monitor(monitor_index),
                        u32::from(width),
                        u32::from(height),
                        preferred_backend,
                    ) {
                        tracing::error!("Capture loop error: {}", e);
                    }
                    streaming_flag.desktop.store(false, Ordering::Release);
                });

                Ok(None)
            }

            RemoteDesktopAction::StartAvnc {
                fps,
                quality,
                width,
                height,
                app_path,
                window_title,
            } => {
                if self.state.capturing.swap(true, Ordering::AcqRel) {
                    tracing::warn!("Remote desktop capture already running, ignoring start");
                    return Ok(None);
                }

                self.state.fps.store(fps.clamp(1, 60), Ordering::Release);
                self.state
                    .quality
                    .store(quality.clamp(0, 51), Ordering::Release);
                self.state.sequence.store(0, Ordering::Relaxed);
                self.state.cursor_visible.store(false, Ordering::Release);
                self.streaming_active.desktop.store(true, Ordering::Release);

                tracing::info!(
                    "Starting aVNC remote capture (fps={}, quality={}, app={}, title={})",
                    fps,
                    quality,
                    app_path,
                    window_title
                );

                let state = self.state.clone();
                let tx = self.response_tx.clone();
                let streaming_flag = self.streaming_active.clone();

                std::thread::spawn(move || {
                    let avnc_session = match crate::plugins::avnc::AvncSession::establish(&app_path, &window_title) {
                        Ok(s) => s,
                        Err(e) => {
                            tracing::error!("Failed to establish aVNC session: {}", e);
                            streaming_flag.desktop.store(false, Ordering::Release);
                            return;
                        }
                    };

                    let hwnd_raw = avnc_session.hwnd_raw();
                    state.target_hwnd.store(hwnd_raw, Ordering::Release);

                    // Resize the target window to the stream resolution to prevent border clipping
                    #[cfg(windows)]
                    {
                        use ::windows::Win32::UI::WindowsAndMessaging::MoveWindow;
                        use ::windows::Win32::Foundation::{HWND, BOOL};
                        let hwnd = HWND(hwnd_raw as isize);
                        unsafe {
                            let _ = MoveWindow(hwnd, 0, 0, width as i32, height as i32, BOOL(1));
                        }
                        tracing::info!("aVNC: Resized target window {:?} to {}x{}", hwnd, width, height);
                    }

                    if let Err(e) = capture_loop(
                        state,
                        tx,
                        CaptureSource::Window(hwnd_raw),
                        u32::from(width),
                        u32::from(height),
                        CaptureBackendPreference::Gdi,
                    ) {
                        tracing::error!("aVNC capture loop error: {}", e);
                    }
                    
                    // avnc_session dropped here, running automatic cleanup
                    streaming_flag.desktop.store(false, Ordering::Release);
                });

                Ok(None)
            }

            RemoteDesktopAction::StopCapture => {
                let was_capturing = self.state.capturing.swap(false, Ordering::SeqCst);
                if was_capturing {
                    tracing::info!("Stopping remote desktop capture");
                }
                self.state.cursor_visible.store(false, Ordering::Release);
                self.streaming_active
                    .desktop
                    .store(false, Ordering::Release);
                Ok(None)
            }

            RemoteDesktopAction::MouseInput {
                x,
                y,
                button,
                action,
            } => {
                #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
                {
                    let hwnd = self.state.target_hwnd.load(Ordering::Relaxed);
                    if x >= 0.0 && y >= 0.0 {
                        self.state.cursor_x.store((x * 65536.0) as u32, Ordering::Release);
                        self.state.cursor_y.store((y * 65536.0) as u32, Ordering::Release);
                        self.state.cursor_visible.store(true, Ordering::Release);
                    }
                    let m_left = self.state.monitor_left.load(Ordering::Relaxed);
                    let m_top = self.state.monitor_top.load(Ordering::Relaxed);
                    let m_width = self.state.monitor_width.load(Ordering::Relaxed);
                    let m_height = self.state.monitor_height.load(Ordering::Relaxed);
                    inject_mouse_input(x, y, button, action, hwnd, m_left, m_top, m_width, m_height);
                }
                Ok(None)
            }

            RemoteDesktopAction::KeyInput { vk_code, action } => {
                #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
                {
                    let hwnd = self.state.target_hwnd.load(Ordering::Relaxed);
                    inject_key_input(vk_code, action, hwnd);
                }
                Ok(None)
            }

            RemoteDesktopAction::SetParams { fps, quality } => {
                if let Some(f) = fps {
                    self.state.fps.store(f.clamp(1, 60), Ordering::Release);
                }
                if let Some(q) = quality {
                    self.state.quality.store(q.clamp(0, 51), Ordering::Release);
                }
                tracing::info!("Updated remote desktop params");
                Ok(None)
            }

            RemoteDesktopAction::RequestKeyframe => {
                self.state.keyframe_requested.store(true, Ordering::Release);
                Ok(None)
            }

            RemoteDesktopAction::EnumerateMonitors => {
                #[cfg(windows)]
                {
                    let tx = self.response_tx.clone();
                    let plugin_id = self.id();
                    tokio::task::spawn_blocking(move || {
                        match crate::plugins::dxgi_capture::enumerate_monitors() {
                            Ok(monitors) => {
                                let resp = RemoteDesktopResponse::Monitors { monitors };
                                if let Ok(encoded) = bincode::serialize(&resp) {
                                    let _ = tx.blocking_send(ClientResponse {
                                        origin_plugin_id: plugin_id,
                                        status: ResponseStatus::Success,
                                        message: None,
                                        data: Some(encoded),
                                    });
                                }
                            }
                            Err(e) => {
                                tracing::error!("Failed to enumerate monitors: {}", e);
                            }
                        }
                    });
                }
                #[cfg(target_os = "linux")]
                {
                    let tx = self.response_tx.clone();
                    let plugin_id = self.id();
                    tokio::task::spawn_blocking(move || {
                        match linux::capture::enumerate_monitors() {
                            Ok(monitors) => {
                                let resp = RemoteDesktopResponse::Monitors { monitors };
                                if let Ok(encoded) = bincode::serialize(&resp) {
                                    let _ = tx.blocking_send(ClientResponse {
                                        origin_plugin_id: plugin_id,
                                        status: ResponseStatus::Success,
                                        message: None,
                                        data: Some(encoded),
                                    });
                                }
                            }
                            Err(e) => {
                                tracing::error!("Failed to enumerate monitors: {}", e);
                            }
                        }
                    });
                }
                #[cfg(target_os = "macos")]
                {
                    let tx = self.response_tx.clone();
                    let plugin_id = self.id();
                    tokio::task::spawn_blocking(move || {
                        match macos::capture::enumerate_monitors() {
                            Ok(monitors) => {
                                let resp = RemoteDesktopResponse::Monitors { monitors };
                                if let Ok(encoded) = bincode::serialize(&resp) {
                                    let _ = tx.blocking_send(ClientResponse {
                                        origin_plugin_id: plugin_id,
                                        status: ResponseStatus::Success,
                                        message: None,
                                        data: Some(encoded),
                                    });
                                }
                            }
                            Err(e) => {
                                tracing::error!("Failed to enumerate monitors: {}", e);
                            }
                        }
                    });
                }
                Ok(None)
            }
        }
    }
}

pub fn capture_loop(
    state: Arc<RemoteDesktopState>,
    tx: mpsc::Sender<ClientResponse>,
    source: CaptureSource,
    action_width: u32,
    action_height: u32,
    preferred_backend: CaptureBackendPreference,
) -> Result<()> {
    #[cfg(windows)]
    unsafe {
        use ::windows::Win32::Media::timeBeginPeriod;
        let _ = timeBeginPeriod(1);
    }

    #[cfg(windows)]
    let _com_guard = windows::capture::COMGuard::new();

    #[cfg(windows)]
    let target_window: Option<::windows::Win32::Foundation::HWND> = match source {
        CaptureSource::Window(hwnd_raw) => Some(::windows::Win32::Foundation::HWND(hwnd_raw as isize)),
        CaptureSource::Monitor(_) => None,
    };
    #[cfg(windows)]
    let is_window_capture = target_window.is_some();
    #[cfg(not(windows))]
    let is_window_capture = false;

    let mut selected_idx = match source {
        CaptureSource::Monitor(idx) => idx,
        CaptureSource::Window(_) => 0,
    };
    let mut physical_w_i32 = 0;
    let mut physical_h_i32 = 0;

    #[cfg(windows)]
    if !is_window_capture {
        let mut populated_state = false;
        if let Ok(monitors) = crate::plugins::dxgi_capture::enumerate_monitors() {
            let selected_monitor = monitors.iter().find(|m| m.id == selected_idx);
            if selected_monitor.is_none() && !monitors.is_empty() {
                tracing::warn!("Selected monitor #{} not found, defaulting to monitor #0", selected_idx);
                selected_idx = 0;
            }
            if let Some(m) = monitors.iter().find(|m| m.id == selected_idx) {
                physical_w_i32 = i32::from(m.width);
                physical_h_i32 = i32::from(m.height);
                state.monitor_left.store(m.left, Ordering::Relaxed);
                state.monitor_top.store(m.top, Ordering::Relaxed);
                state.monitor_width.store(i32::from(m.width), Ordering::Relaxed);
                state.monitor_height.store(i32::from(m.height), Ordering::Relaxed);
                populated_state = true;
            }
        }
        if !populated_state {
            let rects = windows::capture::get_gdi_monitor_rects();
            let safe_idx = if (selected_idx as usize) < rects.len() { selected_idx as usize } else { 0 };
            if let Some(rect) = rects.get(safe_idx) {
                physical_w_i32 = rect.width;
                physical_h_i32 = rect.height;
                state.monitor_left.store(rect.left, Ordering::Relaxed);
                state.monitor_top.store(rect.top, Ordering::Relaxed);
                state.monitor_width.store(rect.width, Ordering::Relaxed);
                state.monitor_height.store(rect.height, Ordering::Relaxed);
            }
        }
    } else {
        {
            let hwnd = target_window.ok_or_else(|| anyhow::anyhow!("Target HWND not specified"))?;
            let mut local_physical_w = 0;
            let mut local_physical_h = 0;
            
            // Defensive first-frame check: retry up to 20 times (2 seconds max) for window to become validly sized
            for attempt in 0..20 {
                let mut rect = ::windows::Win32::Foundation::RECT::default();
                let _ = self::windows::get_physical_window_rect(hwnd, &mut rect);
                let w = ((rect.right - rect.left) as u32) & !1;
                let h = ((rect.bottom - rect.top) as u32) & !1;
                if w >= 16 && h >= 16 {
                    local_physical_w = w;
                    local_physical_h = h;
                    break;
                }
                tracing::info!("GDI Window Capture: Waiting for target window size to become valid (attempt {}/20)", attempt + 1);
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            
            if local_physical_w < 16 || local_physical_h < 16 {
                anyhow::bail!("GDI Window Capture failed: Target window has invalid dimensions (width: {}, height: {})", local_physical_w, local_physical_h);
            }
            
            physical_w_i32 = local_physical_w as i32;
            physical_h_i32 = local_physical_h as i32;
            tracing::info!("GDI Window Capture: Target window rect size: {}x{}", local_physical_w, local_physical_h);
        }
    }

    #[cfg(target_os = "linux")]
    if !is_window_capture {
        let mut populated_state = false;
        if let Ok(monitors) = linux::capture::enumerate_monitors() {
            let selected_monitor = monitors.iter().find(|m| m.id == selected_idx);
            if selected_monitor.is_none() && !monitors.is_empty() {
                tracing::warn!("Selected monitor #{} not found, defaulting to monitor #0", selected_idx);
                selected_idx = 0;
            }
            if let Some(m) = monitors.iter().find(|m| m.id == selected_idx) {
                physical_w_i32 = i32::from(m.width);
                physical_h_i32 = i32::from(m.height);
                state.monitor_left.store(m.left, Ordering::Relaxed);
                state.monitor_top.store(m.top, Ordering::Relaxed);
                state.monitor_width.store(i32::from(m.width), Ordering::Relaxed);
                state.monitor_height.store(i32::from(m.height), Ordering::Relaxed);
                populated_state = true;
            }
        }
        if !populated_state {
            let (vw, vh) = shared::utils::get_screen_dimensions();
            physical_w_i32 = vw;
            physical_h_i32 = vh;
            state.monitor_left.store(0, Ordering::Relaxed);
            state.monitor_top.store(0, Ordering::Relaxed);
            state.monitor_width.store(vw, Ordering::Relaxed);
            state.monitor_height.store(vh, Ordering::Relaxed);
        }
    }

    #[cfg(target_os = "macos")]
    if !is_window_capture {
        let mut populated_state = false;
        if let Ok(monitors) = macos::capture::enumerate_monitors() {
            let selected_monitor = monitors.iter().find(|m| m.id == selected_idx);
            if selected_monitor.is_none() && !monitors.is_empty() {
                tracing::warn!("Selected monitor #{} not found, defaulting to monitor #0", selected_idx);
                selected_idx = 0;
            }
            if let Some(m) = monitors.iter().find(|m| m.id == selected_idx) {
                physical_w_i32 = i32::from(m.width);
                physical_h_i32 = i32::from(m.height);
                state.monitor_left.store(m.left, Ordering::Relaxed);
                state.monitor_top.store(m.top, Ordering::Relaxed);
                state.monitor_width.store(i32::from(m.width), Ordering::Relaxed);
                state.monitor_height.store(i32::from(m.height), Ordering::Relaxed);
                populated_state = true;
            }
        }
        if !populated_state {
            let (vw, vh) = shared::utils::get_screen_dimensions();
            physical_w_i32 = vw;
            physical_h_i32 = vh;
            state.monitor_left.store(0, Ordering::Relaxed);
            state.monitor_top.store(0, Ordering::Relaxed);
            state.monitor_width.store(vw, Ordering::Relaxed);
            state.monitor_height.store(vh, Ordering::Relaxed);
        }
    }

    if physical_w_i32 == 0 || physical_h_i32 == 0 {
        let (vw, vh) = shared::utils::get_screen_dimensions();
        physical_w_i32 = vw;
        physical_h_i32 = vh;
    }

    let mut physical_w = (physical_w_i32 as u32) & !1;
    let mut physical_h = (physical_h_i32 as u32) & !1;

    let mut screen_w = action_width as i32;
    let mut screen_h = action_height as i32;

    if screen_w == 0 || screen_h == 0 {
        screen_w = physical_w as i32;
        screen_h = physical_h as i32;
    }
    screen_w &= !1;
    screen_h &= !1;

    #[cfg(windows)]
    let mut capture_backend = {
        let force_gdi = is_window_capture || preferred_backend == CaptureBackendPreference::Gdi;
        let force_dxgi_only = preferred_backend == CaptureBackendPreference::Dxgi;
        let dxgi_opt = if force_gdi {
            None
        } else {
            match crate::plugins::dxgi_capture::DxgiCapture::try_new(selected_idx, screen_w as u32, screen_h as u32) {
                Ok(dxgi) => Some(dxgi),
                Err(e) => {
                    if force_dxgi_only {
                        tracing::error!("DXGI forced but failed to initialize: {}", e);
                    } else {
                        tracing::warn!("DXGI unavailable ({}), falling back to GDI capture", e);
                    }
                    None
                }
            }
        };

        if let Some(dxgi) = dxgi_opt {
            physical_w = dxgi.width() & !1;
            physical_h = dxgi.height() & !1;
            screen_w = dxgi.width() as i32;
            screen_h = dxgi.height() as i32;
            state.monitor_left.store(dxgi.left, Ordering::Relaxed);
            state.monitor_top.store(dxgi.top, Ordering::Relaxed);
            state.monitor_width.store(dxgi.physical_width() as i32, Ordering::Relaxed);
            state.monitor_height.store(dxgi.physical_height() as i32, Ordering::Relaxed);
            tracing::info!(
                "Using DXGI Desktop Duplication capture (GPU-accelerated), target dimensions: {}x{}",
                screen_w,
                screen_h
            );
            windows::CaptureBackend::Dxgi(dxgi)
        } else {
            let mut monitor_left = 0;
            let mut monitor_top = 0;
            let mut local_physical_w = physical_w;
            let mut local_physical_h = physical_h;

            if is_window_capture {
                {
                    let hwnd = target_window.ok_or_else(|| anyhow::anyhow!("Target HWND not specified"))?;
                    let mut rect = ::windows::Win32::Foundation::RECT::default();
                    let _ = self::windows::get_physical_window_rect(hwnd, &mut rect);
                    local_physical_w = ((rect.right - rect.left) as u32) & !1;
                    local_physical_h = ((rect.bottom - rect.top) as u32) & !1;
                }
            } else {
                let rects = windows::capture::get_gdi_monitor_rects();
                if let Some(&rect) = rects.get(selected_idx as usize) {
                    monitor_left = rect.left;
                    monitor_top = rect.top;
                    local_physical_w = (rect.width as u32) & !1;
                    local_physical_h = (rect.height as u32) & !1;
                } else if !rects.is_empty() {
                    let rect = rects[0];
                    monitor_left = rect.left;
                    monitor_top = rect.top;
                    local_physical_w = (rect.width as u32) & !1;
                    local_physical_h = (rect.height as u32) & !1;
                }
            }

            physical_w = local_physical_w;
            physical_h = local_physical_h;

            windows::capture::init_gdi(
                state.clone(),
                is_window_capture,
                target_window,
                monitor_left,
                monitor_top,
                physical_w,
                physical_h,
            )?
        }
    };

    #[cfg(target_os = "linux")]
    let mut capture_backend = {
        let monitor_left = state.monitor_left.load(Ordering::Relaxed);
        let monitor_top = state.monitor_top.load(Ordering::Relaxed);
        let x11_cap = linux::capture::init_x11(state.clone(), monitor_left, monitor_top, physical_w, physical_h)?;
        tracing::info!(
            "Using SOTA X11 capture, target dimensions: {}x{}",
            screen_w,
            screen_h
        );
        linux::CaptureBackend::X11(x11_cap)
    };

    #[cfg(target_os = "macos")]
    let mut capture_backend = {
        let monitor_left = state.monitor_left.load(Ordering::Relaxed);
        let monitor_top = state.monitor_top.load(Ordering::Relaxed);
        let macos_cap = macos::capture::init_macos(state.clone(), selected_idx, monitor_left, monitor_top, physical_w, physical_h)?;
        tracing::info!(
            "Using SOTA macOS CoreGraphics capture, target dimensions: {}x{}",
            screen_w,
            screen_h
        );
        macos::CaptureBackend::Macos(macos_cap)
    };

    #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
    let mut capture_backend = {
        anyhow::bail!("Screen capture only supported on Windows, Linux, and macOS")
    };

    let initial_quality = state.quality.load(Ordering::Acquire);
    let initial_fps = f32::from(state.fps.load(Ordering::Acquire));
    let initial_bitrate = shared::utils::quality_to_bitrate(initial_quality, screen_w, screen_h);

    let mut encoder = UniversalEncoder::try_new(
        screen_w as u32,
        screen_h as u32,
        initial_fps as u32,
        initial_bitrate,
    )?;

    let start_time = std::time::Instant::now();
    let mut frame_count: u64 = 0;
    let mut last_quality = initial_quality;
    let mut last_effective_fps = initial_fps as u8;

    #[cfg(windows)]
    let mut use_dxgi = matches!(capture_backend, windows::CaptureBackend::Dxgi(_));
    #[cfg(not(windows))]
    let use_dxgi = false;

    let mut physical_pixel_count = (physical_w * physical_h) as usize;
    let mut needs_scaling = (physical_w as i32 != screen_w) || (physical_h as i32 != screen_h);
    let mut scaled_bgra_buffer = if !use_dxgi && needs_scaling {
        vec![0u8; (screen_w * screen_h * 4) as usize]
    } else {
        Vec::new()
    };

    let mut yuv_planes = Yuv420Planes::new(screen_w as usize, screen_h as usize);
    let mut last_encode_time = std::time::Instant::now();
    let mut consecutive_dxgi_errors = 0;

    let mut grid_state: Option<GridState> = None;

    // Trigger initial capture if using GDI, X11 or MacOS
    #[cfg(windows)]
    if let windows::CaptureBackend::Gdi(gdi_cap) = &capture_backend {
        gdi_cap.capture_async_trigger();
    }
    #[cfg(target_os = "linux")]
    if let linux::CaptureBackend::X11(x11_cap) = &capture_backend {
        x11_cap.capture_async_trigger();
    }
    #[cfg(target_os = "macos")]
    if let macos::CaptureBackend::Macos(macos_cap) = &capture_backend {
        macos_cap.capture_async_trigger();
    }

    while state.capturing.load(Ordering::Acquire) {
        let frame_start = std::time::Instant::now();
        let force_keyframe = state.keyframe_requested.swap(false, Ordering::AcqRel);

        let current_user_quality = state.quality.load(Ordering::Acquire);
        let current_user_fps = state.fps.load(Ordering::Acquire);

        let effective_fps = u64::from(current_user_fps);
        let frame_interval = std::time::Duration::from_micros(1_000_000 / effective_fps.max(1));

        let effective_quality = current_user_quality;
        let current_effective_fps = current_user_fps;
        if effective_quality != last_quality || current_effective_fps != last_effective_fps {
            encoder.update_params(effective_quality, current_effective_fps, screen_w as u32, screen_h as u32)?;
            last_quality = effective_quality;
            last_effective_fps = current_effective_fps;
        }

        // Window check and dynamic resizing
        #[cfg(windows)]
        if is_window_capture {
            let hwnd = target_window.ok_or_else(|| anyhow::anyhow!("Target HWND not specified"))?;
            
            unsafe {
                use ::windows::Win32::UI::WindowsAndMessaging::{IsIconic, ShowWindow, SW_SHOWNOACTIVATE, IsWindow};
                if !IsWindow(hwnd).as_bool() {
                    tracing::info!("Target window was closed. Ending capture loop.");
                    break;
                }
                
                if frame_count.is_multiple_of(10) && IsIconic(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }
            }

            // Handle window resize dynamically
            let mut rect = ::windows::Win32::Foundation::RECT::default();
            let _ = self::windows::get_physical_window_rect(hwnd, &mut rect);
            let mut curr_w = ((rect.right - rect.left) as u32) & !1;
            let mut curr_h = ((rect.bottom - rect.top) as u32) & !1;

            // For window capture (aVNC), continuously enforce that the target window matches the stream resolution
            if is_window_capture && (curr_w != screen_w as u32 || curr_h != screen_h as u32) {
                unsafe {
                    use ::windows::Win32::UI::WindowsAndMessaging::MoveWindow;
                    use ::windows::Win32::Foundation::BOOL;
                    let _ = MoveWindow(hwnd, 0, 0, screen_w, screen_h, BOOL(1));
                    let _ = self::windows::get_physical_window_rect(hwnd, &mut rect);
                }
                curr_w = ((rect.right - rect.left) as u32) & !1;
                curr_h = ((rect.bottom - rect.top) as u32) & !1;
                tracing::info!("aVNC: Enforced target window size to match stream resolution: {}x{}", curr_w, curr_h);
            }
            if curr_w >= 16 && curr_h >= 16 && (curr_w != physical_w || curr_h != physical_h) {
                tracing::info!("Window resized from {}x{} to {}x{}. Recreating DIB section.", physical_w, physical_h, curr_w, curr_h);
                let mut success = false;
                if let windows::CaptureBackend::Gdi(gdi_cap) = &mut capture_backend {
                    success = gdi_cap.resize(curr_w, curr_h);
                }
                if success {
                    physical_w = curr_w;
                    physical_h = curr_h;
                    physical_pixel_count = (physical_w * physical_h) as usize;
                    needs_scaling = (physical_w as i32 != screen_w) || (physical_h as i32 != screen_h);
                    if needs_scaling {
                        scaled_bgra_buffer = vec![0u8; (screen_w * screen_h * 4) as usize];
                    }
                } else {
                    continue;
                }
            }
        }

        yuv_planes.is_nv12 = false;
        let mut is_nv12 = false;
        let capture_start = std::time::Instant::now();

        #[cfg(windows)]
        {
            let timeout_ms = if frame_count == 0 { 1000 } else { 16 };
            let force_encode = force_keyframe
                || frame_count == 0
                || frame_start.duration_since(last_encode_time).as_secs() >= 2;

            match &mut capture_backend {
                windows::CaptureBackend::Dxgi(dxgi) => {
                    match dxgi.capture_frame(&mut yuv_planes, timeout_ms, encoder.prefers_nv12()) {
                        Ok(true) => {
                            is_nv12 = encoder.prefers_nv12();
                            consecutive_dxgi_errors = 0;
                        }
                        Ok(false) => {
                            consecutive_dxgi_errors = 0;
                            if !force_encode && frame_count > 0 {
                                let elapsed = frame_start.elapsed();
                                if elapsed < frame_interval {
                                    std::thread::sleep(frame_interval - elapsed);
                                }
                                continue;
                            }
                        }
                        Err(e) => {
                            tracing::error!("DXGI capture error: {}", e);
                            consecutive_dxgi_errors += 1;

                            if consecutive_dxgi_errors >= 5 {
                                tracing::warn!("DXGI capture failed consecutively 5 times. Transitioning to GDI fallback...");
                                let monitor_idx = match source {
                                    CaptureSource::Monitor(idx) => idx,
                                    CaptureSource::Window(_) => 0,
                                };
                                let rects = windows::capture::get_gdi_monitor_rects();
                                let mut monitor_left = 0;
                                let mut monitor_top = 0;
                                let mut local_physical_w = physical_w;
                                let mut local_physical_h = physical_h;
                                if let Some(&rect) = rects.get(monitor_idx as usize) {
                                    monitor_left = rect.left;
                                    monitor_top = rect.top;
                                    local_physical_w = (rect.width as u32) & !1;
                                    local_physical_h = (rect.height as u32) & !1;
                                }
                                
                                physical_w = local_physical_w;
                                physical_h = local_physical_h;
                                physical_pixel_count = (physical_w * physical_h) as usize;
                                needs_scaling = (physical_w as i32 != screen_w) || (physical_h as i32 != screen_h);
                                if needs_scaling {
                                    scaled_bgra_buffer = vec![0u8; (screen_w * screen_h * 4) as usize];
                                }
                                
                                if let Ok(fallback) = windows::capture::init_gdi(state.clone(), is_window_capture, target_window, monitor_left, monitor_top, physical_w, physical_h) {
                                    capture_backend = fallback;
                                    use_dxgi = false;
                                    tracing::info!("Successfully transitioned to GDI fallback.");
                                    if let windows::CaptureBackend::Gdi(gdi_cap) = &capture_backend {
                                        gdi_cap.capture_async_trigger();
                                    }
                                }
                            }

                            let elapsed = frame_start.elapsed();
                            if elapsed < frame_interval {
                                std::thread::sleep(frame_interval - elapsed);
                            }
                            continue;
                        }
                    }
                }
                windows::CaptureBackend::Gdi(gdi_cap) => {
                    if let Err(e) = gdi_cap.capture_async_wait() {
                        tracing::warn!("GDI async capture wait failed: {}", e);
                        let elapsed = frame_start.elapsed();
                        if elapsed < frame_interval {
                            std::thread::sleep(frame_interval - elapsed);
                        }
                        continue;
                    }
                    gdi_cap.capture_async_trigger();
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            match &mut capture_backend {
                linux::CaptureBackend::X11(x11_cap) => {
                    if let Err(e) = x11_cap.capture_async_wait() {
                        tracing::warn!("X11 async capture wait failed: {}", e);
                        let elapsed = frame_start.elapsed();
                        if elapsed < frame_interval {
                            std::thread::sleep(frame_interval - elapsed);
                        }
                        continue;
                    }
                    x11_cap.capture_async_trigger();
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            match &mut capture_backend {
                macos::CaptureBackend::Macos(macos_cap) => {
                    if let Err(e) = macos_cap.capture_async_wait() {
                        tracing::warn!("macOS async capture wait failed: {}", e);
                        let elapsed = frame_start.elapsed();
                        if elapsed < frame_interval {
                            std::thread::sleep(frame_interval - elapsed);
                        }
                        continue;
                    }
                    macos_cap.capture_async_trigger();
                }
            }
        }

        #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
        {
            tracing::error!("Screen capture only supported on Windows, Linux, and macOS");
            break;
        }

        let capture_elapsed = capture_start.elapsed();

        if tx.capacity() < 5 {
            tracing::warn!("Network busy, skipping frame capture (capacity: {})", tx.capacity());
            let elapsed = frame_start.elapsed();
            if elapsed < frame_interval {
                std::thread::sleep(frame_interval - elapsed);
            }
            continue;
        }

        let encode_start = std::time::Instant::now();
        
        #[cfg(windows)]
        let bgra_slice = unsafe {
            match &capture_backend {
                windows::CaptureBackend::Dxgi(_) => &[],
                windows::CaptureBackend::Gdi(gdi_cap) => {
                    let ptr = gdi_cap.get_front_pixel_ptr();
                    if ptr.is_null() {
                        &[]
                    } else {
                        std::slice::from_raw_parts(ptr as *const u8, physical_pixel_count * 4)
                    }
                }
            }
        };
        #[cfg(target_os = "linux")]
        let bgra_slice = unsafe {
            match &capture_backend {
                linux::CaptureBackend::X11(x11_cap) => {
                    let ptr = x11_cap.get_front_pixel_ptr();
                    if ptr.is_null() {
                        &[]
                    } else {
                        std::slice::from_raw_parts(ptr as *const u8, physical_pixel_count * 4)
                    }
                }
            }
        };
        #[cfg(target_os = "macos")]
        let bgra_slice = unsafe {
            match &capture_backend {
                macos::CaptureBackend::Macos(macos_cap) => {
                    let ptr = macos_cap.get_front_pixel_ptr();
                    if ptr.is_null() {
                        &[]
                    } else {
                        std::slice::from_raw_parts(ptr as *const u8, physical_pixel_count * 4)
                    }
                }
            }
        };
        #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
        let bgra_slice: &[u8] = &[];

        let mut force_encode_frame = force_keyframe
            || frame_count == 0
            || frame_start.duration_since(last_encode_time).as_secs() >= 2;
        let mut has_changes = true;
        let mut skip_full_yuv = false;
        let mut changed_blocks_list = Vec::new();

        let bgra_to_process = if !use_dxgi {
            if bgra_slice.is_empty() {
                bgra_slice
            } else {
                let pw = physical_w as usize;
                let ph = physical_h as usize;
                
                if grid_state.as_ref().map_or(true, |s| s.width != pw || s.height != ph) {
                    let grid_w = (pw + 63) / 64;
                    let grid_h = (ph + 63) / 64;
                    grid_state = Some(GridState {
                        width: pw,
                        height: ph,
                        persistent_bgra: vec![0u8; pw * ph * 4],
                        prev_hashes: vec![0u64; grid_w * grid_h],
                    });
                    force_encode_frame = true;
                }
                
                if let Some(state) = &mut grid_state {
                    let grid_w = (pw + 63) / 64;
                    let grid_h = (ph + 63) / 64;
                    let total_blocks = grid_w * grid_h;
                    
                    let mut hashes = vec![0u64; total_blocks];
                    use rayon::prelude::*;
                    hashes.par_iter_mut().enumerate().for_each(|(idx, h)| {
                        let by = idx / grid_w;
                        let bx = idx % grid_w;
                        let x_start = bx * 64;
                        let y_start = by * 64;
                        let block_w = std::cmp::min(64, pw - x_start);
                        let block_h = std::cmp::min(64, ph - y_start);
                        *h = hash_block(bgra_slice, pw, ph, bx, by, block_w, block_h);
                    });
                    
                    for (idx, &hash) in hashes.iter().enumerate() {
                        let by = idx / grid_w;
                        let bx = idx % grid_w;
                        
                        if force_encode_frame || state.prev_hashes[idx] != hash {
                            state.prev_hashes[idx] = hash;
                            
                            let x_start = bx * 64;
                            let y_start = by * 64;
                            let block_w = std::cmp::min(64, pw - x_start);
                            let block_h = std::cmp::min(64, ph - y_start);
                            
                            changed_blocks_list.push((bx, by, block_w, block_h));
                            
                            if needs_scaling {
                                for r in 0..block_h {
                                    let offset = (y_start + r) * pw * 4 + x_start * 4;
                                    let len = block_w * 4;
                                    state.persistent_bgra[offset..offset + len]
                                        .copy_from_slice(&bgra_slice[offset..offset + len]);
                                }
                            }
                        }
                    }
                    
                    let changed_blocks = changed_blocks_list.len();
                    
                    // Adaptive threshold: use block-level YUV only if few blocks changed and not forced keyframe
                    if !needs_scaling && changed_blocks <= total_blocks * 15 / 100 && !force_encode_frame {
                        skip_full_yuv = true;
                    }
                    
                    if changed_blocks == 0 && !force_encode_frame {
                        has_changes = false;
                    }
                    
                    &state.persistent_bgra
                } else {
                    bgra_slice
                }
            }
        } else {
            bgra_slice
        };

        if !use_dxgi && !has_changes {
            frame_count += 1;
            let elapsed = frame_start.elapsed();
            if elapsed < frame_interval {
                std::thread::sleep(frame_interval - elapsed);
            }
            continue;
        }

        if is_nv12 {
            // Already NV12
        } else if use_dxgi {
            // DXGI unchanged frame under force_encode: keep previous YUV planes
        } else if skip_full_yuv {
            // Convert only the changed blocks directly to YUV!
            for (bx, by, block_w, block_h) in &changed_blocks_list {
                yuv_planes.convert_block_bgra(bgra_slice, physical_w as usize, *bx, *by, *block_w, *block_h);
            }
        } else if needs_scaling {
            shared::scale::nearest_neighbor_scale(
                bgra_to_process,
                physical_w as usize,
                physical_h as usize,
                &mut scaled_bgra_buffer,
                screen_w as usize,
                screen_h as usize,
            );
            yuv_planes.from_bgra(&scaled_bgra_buffer);
        } else {
            yuv_planes.from_bgra(bgra_slice);
        }
        let yuv_elapsed = encode_start.elapsed();

        let is_keyframe = force_keyframe || frame_count == 0 || frame_count.is_multiple_of(effective_fps * 2);

        let actual_encode_start = std::time::Instant::now();
        let encode_res = encoder.encode(&yuv_planes, is_keyframe);

        match encode_res {
            Ok((bytes, actual_is_keyframe)) => {
                let encode_elapsed = actual_encode_start.elapsed();
                let seq = state.sequence.fetch_add(1, Ordering::Relaxed);
                let timestamp_ms = start_time.elapsed().as_millis() as u64;

                let mut serialization_buf = Vec::with_capacity(256 * 1024);
                serialization_buf.push(1);
                let mut flag = u8::from(actual_is_keyframe);
                if !use_dxgi {
                    flag |= 2;
                }
                serialization_buf.push(flag);
                serialization_buf.extend_from_slice(&timestamp_ms.to_le_bytes());
                serialization_buf.extend_from_slice(&seq.to_le_bytes());
                serialization_buf.extend_from_slice(&(screen_w as u16).to_le_bytes());
                serialization_buf.extend_from_slice(&(screen_h as u16).to_le_bytes());

                serialization_buf.extend_from_slice(&bytes);
                let nal_buf_len = bytes.len();

                if nal_buf_len > 0 {
                    let client_response = ClientResponse {
                        origin_plugin_id: ::shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
                        status: ResponseStatus::Success,
                        message: None,
                        data: Some(serialization_buf),
                    };

                    if tx.blocking_send(client_response).is_err() {
                        tracing::warn!("Response channel closed, stopping capture");
                        break;
                    }
                    last_encode_time = std::time::Instant::now();

                    if seq.is_multiple_of(30) {
                        tracing::debug!(
                            "Capture #{} | cap: {}ms, yuv: {}ms, enc: {}ms | size: {}B",
                            seq,
                            capture_elapsed.as_millis(),
                            yuv_elapsed.as_millis(),
                            encode_elapsed.as_millis(),
                            nal_buf_len
                        );
                    }
                }
            }
            Err(e) => {
                tracing::error!("H.264 encode error: {}", e);
            }
        }

        frame_count += 1;

        let elapsed = frame_start.elapsed();
        if elapsed < frame_interval {
            std::thread::sleep(frame_interval - elapsed);
        }
    }

    state.target_hwnd.store(0, Ordering::Release);

    tracing::info!("Capture loop ended after {} frames", frame_count);

    let status_resp = RemoteDesktopResponse::Status {
        capturing: false,
        fps: 0.0,
        bitrate_kbps: 0,
        resolution: (screen_w as u16, screen_h as u16),
    };
    if let Ok(encoded) = bincode::serialize(&status_resp) {
        let _ = tx.blocking_send(ClientResponse {
            origin_plugin_id: ::shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
            status: ResponseStatus::Success,
            message: None,
            data: Some(encoded),
        });
    }

    #[cfg(windows)]
    unsafe {
        use ::windows::Win32::Media::timeEndPeriod;
        let _ = timeEndPeriod(1);
    }

    Ok(())
}
