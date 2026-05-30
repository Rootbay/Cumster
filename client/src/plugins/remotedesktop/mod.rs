use anyhow::Result;
use async_trait::async_trait;
use shared::models::remotedesktop::{RemoteDesktopAction, RemoteDesktopResponse, CaptureBackendPreference};
use shared::protocol::response::{ClientResponse, ResponseStatus};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use tokio::sync::mpsc;

use super::Plugin;

pub mod capture;
pub mod input;
pub mod yuv;
pub mod bench;
#[cfg(windows)]
pub mod mf_encoder;

use capture::{capture_loop, CaptureSource};

// Re-export input functions if needed
#[cfg(any(windows, target_os = "linux"))]
pub use input::{inject_key_input, inject_mouse_input};
pub use yuv::Yuv420Planes;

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

                // Spawn the capture loop on a blocking thread (GDI calls are blocking)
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
                #[cfg(any(windows, target_os = "linux"))]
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
                #[cfg(any(windows, target_os = "linux"))]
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
                        match crate::plugins::remotedesktop::capture::x11::enumerate_monitors() {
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
