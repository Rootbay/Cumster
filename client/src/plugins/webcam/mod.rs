use super::Plugin;
use crate::plugins::remotedesktop::Yuv420Planes;
use anyhow::Result;
use async_trait::async_trait;
use openh264::encoder::{Encoder, EncoderConfig, RateControlMode, UsageType};
use shared::models::webcam::{WebcamAction, WebcamDevice, WebcamResponse};
use shared::protocol::response::{ClientResponse, ResponseStatus};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc;

fn generate_mock_frame(width: u32, height: u32, frame_idx: u64, buffer: &mut [u8]) {
    let w = width as i32;
    let h = height as i32;
    let t = frame_idx as f64 * 0.05;
    
    let t_cos = t.cos();
    let t_sin = t.sin();
    let t_cos_1_5 = (t * 1.5).cos();

    let ball_r = 45.0;
    let cx = (w as f64 / 2.0) + (w as f64 / 3.0) * t_cos;
    let cy = (h as f64 / 2.0) + (h as f64 / 3.0) * t_sin;

    let b_base = t_sin * 40.0;
    let g_base = t_cos * 40.0;
    let r_base = t_cos_1_5 * 30.0;

    let w_inv = 1.0 / w as f64;
    let h_inv = 1.0 / h as f64;
    let wh_inv = 1.0 / (w + h) as f64;

    for y in 0..h {
        let y_f = y as f64;
        let row_offset = (y as usize * w as usize) * 4;
        let g_val = (((y_f * h_inv) * 220.0 + g_base).clamp(0.0, 255.0)) as u8;

        for x in 0..w {
            let x_f = x as f64;
            let pixel_offset = row_offset + (x as usize * 4);
            
            let dx = x_f - cx;
            let dy = y_f - cy;
            let dist_sq = dx * dx + dy * dy;
            
            if dist_sq < ball_r * ball_r {
                buffer[pixel_offset] = 0;                     // B
                buffer[pixel_offset + 1] = 180;               // G
                buffer[pixel_offset + 2] = 255;               // R
                buffer[pixel_offset + 3] = 255;               // A
            } else {
                let b = (((x_f * w_inv) * 220.0 + b_base).clamp(0.0, 255.0)) as u8;
                let r = ((((x_f + y_f) * wh_inv) * 140.0 + r_base).clamp(0.0, 255.0)) as u8;
                
                buffer[pixel_offset] = b;
                buffer[pixel_offset + 1] = g_val;
                buffer[pixel_offset + 2] = r;
                buffer[pixel_offset + 3] = 255;
            }
        }
    }
}

#[cfg(windows)]
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};

#[cfg(windows)]
struct TimerPeriodGuard;

#[cfg(windows)]
impl TimerPeriodGuard {
    fn new() -> Self {
        unsafe {
            let _ = timeBeginPeriod(1);
        }
        Self
    }
}

#[cfg(windows)]
impl Drop for TimerPeriodGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = timeEndPeriod(1);
        }
    }
}

pub mod bench;

pub struct WebcamPlugin {
    response_sender: mpsc::Sender<ClientResponse>,
    capturing: Arc<AtomicBool>,
    streaming_flag: Arc<crate::plugins::StreamingState>,
}

impl WebcamPlugin {
    pub fn new(
        response_sender: mpsc::Sender<ClientResponse>,
        streaming_flag: Arc<crate::plugins::StreamingState>,
    ) -> Self {
        Self {
            response_sender,
            capturing: Arc::new(AtomicBool::new(false)),
            streaming_flag,
        }
    }

    fn get_devices(&self) -> Result<Vec<u8>> {
        let count = escapi::num_devices();
        let mut devices = Vec::new();
        for i in 0..count {
            let name = match escapi::init(i, 640, 480, 1) {
                Ok(device) => device.name(),
                Err(_) => format!("Camera {i}"),
            };
            devices.push(WebcamDevice {
                index: i as u32,
                name,
            });
        }
        if devices.is_empty() {
            devices.push(WebcamDevice {
                index: 999,
                name: "Virtual Mock Camera (Fallback)".to_string(),
            });
        }
        let resp = WebcamResponse::Devices { devices };
        Ok(bincode::serialize(&resp)?)
    }

    fn start(&self, device_index: u32, fps: u32) -> Result<()> {
        if self.capturing.load(Ordering::Acquire) {
            return Ok(());
        }

        self.capturing.store(true, Ordering::Release);
        self.streaming_flag.webcam.store(true, Ordering::Release);

        let capturing = self.capturing.clone();
        let tx = self.response_sender.clone();
        let streaming_flag = self.streaming_flag.clone();

        std::thread::spawn(move || {
            #[cfg(windows)]
            let _timer_guard = TimerPeriodGuard::new();

            let width: u32 = 640;
            let height: u32 = 480;

            let mut is_mock = device_index == 999;
            let mut mock_buffer = vec![0u8; (width * height * 4) as usize];
            let mut mock_frame_idx = 0u64;

            let camera = if is_mock {
                None
            } else {
                match escapi::init(device_index as usize, width, height, u64::from(fps.max(1))) {
                    Ok(cam) => Some(cam),
                    Err(e) => {
                        tracing::warn!("Failed to open physical webcam: {}. Falling back to virtual camera.", e);
                        is_mock = true;
                        None
                    }
                }
            };

            // Setup H.264 Encoder
            let bitrate = (width * height) as f32 * 3.8 * 0.5; // Moderate bitrate for camera
            let config = EncoderConfig::new()
                .set_bitrate_bps(bitrate as u32)
                .max_frame_rate(fps as f32)
                .rate_control_mode(RateControlMode::Bitrate)
                .usage_type(UsageType::CameraVideoRealTime)
                .enable_skip_frame(true);

            let api = openh264::OpenH264API::from_source();
            let mut encoder = match Encoder::with_api_config(api, config) {
                Ok(enc) => enc,
                Err(e) => {
                    tracing::error!("Failed to init H.264 encoder: {}", e);
                    capturing.store(false, Ordering::Release);
                    streaming_flag.webcam.store(false, Ordering::Release);
                    return;
                }
            };

            let mut yuv_planes = Yuv420Planes::new(width as usize, height as usize);
            let mut nal_buf: Vec<u8> = Vec::with_capacity(256 * 1024);
            let mut serialize_buf: Vec<u8> = Vec::with_capacity(256 * 1024 + 100);
            let mut frame_count: u64 = 0;
            let stream_start = std::time::Instant::now();
            let frame_duration = std::time::Duration::from_secs_f32(1.0 / (fps.max(1) as f32));

            while capturing.load(Ordering::Acquire) {
                let start_time = std::time::Instant::now();

                let pixels = if is_mock {
                    generate_mock_frame(width as u32, height as u32, mock_frame_idx, &mut mock_buffer);
                    mock_frame_idx += 1;
                    &mock_buffer
                } else {
                    match camera.as_ref().unwrap().capture() {
                        Ok(p) => p,
                        Err(e) => {
                            tracing::error!("Webcam capture failed: {}", e);
                            break;
                        }
                    }
                };

                // Convert BGRA to YUV420p directly using the optimized function
                yuv_planes.from_bgra(pixels);

                let is_keyframe =
                    frame_count == 0 || frame_count.is_multiple_of(u64::from(fps) * 2);
                if is_keyframe {
                    encoder.force_intra_frame();
                }

                match encoder.encode(&yuv_planes) {
                    Ok(bitstream) => {
                        nal_buf.clear();
                        bitstream.write_vec(&mut nal_buf);

                        if !nal_buf.is_empty() {
                            let timestamp_ms = stream_start.elapsed().as_millis() as u64;

                            let resp = WebcamResponse::Frame {
                                width: width as u16,
                                height: height as u16,
                                is_keyframe,
                                nal_data: std::mem::take(&mut nal_buf),
                                timestamp_ms,
                                sequence: frame_count,
                            };

                            serialize_buf.clear();
                            if bincode::serialize_into(&mut serialize_buf, &resp).is_ok() {
                                let _ = tx.blocking_send(ClientResponse {
                                    origin_plugin_id: 7, // Webcam plugin ID
                                    status: ResponseStatus::Success,
                                    message: None,
                                    data: Some(serialize_buf.clone()),
                                });
                            }

                            // Restore the vec with its original allocated capacity so we reuse it in the next frame
                            if let WebcamResponse::Frame { nal_data, .. } = resp {
                                nal_buf = nal_data;
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("H.264 encode error: {}", e);
                    }
                }

                frame_count += 1;

                let elapsed = start_time.elapsed();
                if elapsed < frame_duration {
                    std::thread::sleep(frame_duration.checked_sub(elapsed).unwrap());
                }
            }

            streaming_flag.webcam.store(false, Ordering::Release);
        });

        Ok(())
    }

    fn stop(&self) {
        self.capturing.store(false, Ordering::Release);
        self.streaming_flag.webcam.store(false, Ordering::Release);
    }
}

#[async_trait]
impl Plugin for WebcamPlugin {
    fn id(&self) -> u16 {
        7
    }

    fn name(&self) -> &'static str {
        "webcam"
    }

    async fn handle_message(&self, _action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        let action: WebcamAction = match bincode::deserialize(payload) {
            Ok(a) => a,
            Err(e) => {
                tracing::error!("Failed to deserialize WebcamAction: {}", e);
                return Ok(None);
            }
        };

        match action {
            WebcamAction::GetDevices => {
                let data = self.get_devices()?;
                Ok(Some(data))
            }
            WebcamAction::Start { device_index, fps } => {
                self.start(device_index, fps)?;
                Ok(None)
            }
            WebcamAction::Stop => {
                self.stop();
                Ok(None)
            }
        }
    }
}
