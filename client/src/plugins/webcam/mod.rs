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
use nokhwa::Camera;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::pixel_format::RgbAFormat;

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
        use nokhwa::query;
        use nokhwa::utils::ApiBackend;

        let cameras = query(ApiBackend::Auto).unwrap_or_default();
        let mut devices = Vec::new();
        for (i, camera) in cameras.into_iter().enumerate() {
            devices.push(WebcamDevice {
                index: i as u32,
                name: camera.human_name(),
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

            let camera_res = (|| -> Result<Camera> {
                let index = CameraIndex::Index(device_index);
                let format = RequestedFormat::new::<RgbAFormat>(
                    RequestedFormatType::Exact(nokhwa::utils::CameraFormat::new(
                        nokhwa::utils::Resolution::new(width, height),
                        nokhwa::utils::FrameFormat::MJPEG,
                        fps,
                    ))
                );
                Ok(Camera::new(index, format)?)
            })();

            let mut camera = match camera_res {
                Ok(cam) => cam,
                Err(_) => {
                    // Fallback to highest frame rate/any standard format supported by hardware
                    let index = CameraIndex::Index(device_index);
                    let format = RequestedFormat::new::<RgbAFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
                    match Camera::new(index, format) {
                        Ok(cam) => cam,
                        Err(e) => {
                            tracing::error!("Failed to open camera: {}", e);
                            capturing.store(false, Ordering::Release);
                            streaming_flag.webcam.store(false, Ordering::Release);
                            return;
                        }
                    }
                }
            };

            if let Err(e) = camera.open_stream() {
                tracing::error!("Failed to open camera stream: {}", e);
                capturing.store(false, Ordering::Release);
                streaming_flag.webcam.store(false, Ordering::Release);
                return;
            }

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

                let frame = match camera.frame() {
                    Ok(f) => f,
                    Err(e) => {
                        tracing::error!("Failed to capture camera frame: {}", e);
                        break;
                    }
                };

                let decoded = match frame.decode_image::<RgbAFormat>() {
                    Ok(img) => img,
                    Err(e) => {
                        tracing::error!("Failed to decode camera frame: {}", e);
                        break;
                    }
                };

                let mut pixels = decoded.into_raw();

                // Swap R and B channels in-place to convert RGBA to BGRA
                for pixel in pixels.chunks_exact_mut(4) {
                    let r = pixel[0];
                    pixel[0] = pixel[2]; // B
                    pixel[2] = r;        // R
                }

                // Convert BGRA to YUV420p directly using the optimized function
                yuv_planes.from_bgra(&pixels);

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
