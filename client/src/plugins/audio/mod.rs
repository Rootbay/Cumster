use super::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use shared::models::audio::{AudioAction, AudioDevice, AudioResponse};
use shared::protocol::response::{ClientResponse, ResponseStatus};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

pub mod bench;

pub struct AudioPlugin {
    response_sender: mpsc::Sender<ClientResponse>,
    active_stream_tx: Arc<Mutex<Option<std::sync::mpsc::Sender<()>>>>,
    streaming_flag: Arc<crate::plugins::StreamingState>,
}

impl AudioPlugin {
    pub fn new(
        response_sender: mpsc::Sender<ClientResponse>,
        streaming_flag: Arc<crate::plugins::StreamingState>,
    ) -> Self {
        Self {
            response_sender,
            active_stream_tx: Arc::new(Mutex::new(None)),
            streaming_flag,
        }
    }

    fn enumerate_devices(&self) -> Result<Vec<u8>> {
        let host = cpal::default_host();
        let mut devices_list = Vec::new();

        let default_input = host.default_input_device().and_then(|d| d.name().ok());
        let default_output = host.default_output_device().and_then(|d| d.name().ok());

        if let Ok(devices) = host.input_devices() {
            for device in devices {
                if let Ok(name) = device.name() {
                    let is_default = default_input.as_ref() == Some(&name);
                    devices_list.push(AudioDevice {
                        name,
                        is_input: true,
                        is_default,
                    });
                }
            }
        }

        if let Ok(devices) = host.output_devices() {
            for device in devices {
                if let Ok(name) = device.name() {
                    let is_default = default_output.as_ref() == Some(&name);
                    devices_list.push(AudioDevice {
                        name,
                        is_input: false,
                        is_default,
                    });
                }
            }
        }

        let resp = AudioResponse::DeviceList {
            devices: devices_list,
        };
        Ok(bincode::serialize(&resp)?)
    }

    fn start_stream(&self, device_name: &str, is_input: bool) -> Result<Vec<u8>> {
        self.stop_stream()?;

        let device_name = device_name.to_string();
        let sender = self.response_sender.clone();

        let host = cpal::default_host();
        let device = if is_input {
            if let Ok(mut devs) = host.input_devices() {
                devs.find(|x| x.name().unwrap_or_default() == device_name)
            } else {
                None
            }
        } else {
            if let Ok(mut devs) = host.output_devices() {
                devs.find(|x| x.name().unwrap_or_default() == device_name)
            } else {
                None
            }
        };

        let device = match device {
            Some(d) => d,
            None => {
                return Ok(bincode::serialize(&AudioResponse::Error {
                    message: "Device not found".to_string(),
                })?);
            }
        };

        let config = device
            .default_input_config()
            .or_else(|_| device.default_output_config())
            .unwrap();

        let sample_rate = config.sample_rate().0;
        let channels = config.channels();
        let sample_format = config.sample_format();
        let _is_f32 = sample_format == cpal::SampleFormat::F32;
        let stream_config: cpal::StreamConfig = config.into();

        let factor = (sample_rate / 16000).max(1) as usize;
        let target_sample_rate = sample_rate / factor as u32;

        let (tx, rx) = std::sync::mpsc::channel();
        let (raw_tx, raw_rx) = std::sync::mpsc::channel::<Vec<u8>>();

        // Dedicated compression and transmission thread
        let sender_clone = sender.clone();
        std::thread::spawn(move || {
            use std::io::Write;
            let mut accumulator = Vec::new();
            // 4KB buffer before compression for low-latency, low-bandwidth transmission
            let flush_threshold = 4096;

            while let Ok(raw_data) = raw_rx.recv() {
                if raw_data.is_empty() {
                    break; // Stop signal
                }
                accumulator.extend_from_slice(&raw_data);

                if accumulator.len() >= flush_threshold {
                    let mut encoder =
                        flate2::write::ZlibEncoder::new(Vec::with_capacity(1024), flate2::Compression::fast());
                    if encoder.write_all(&accumulator).is_ok() {
                        if let Ok(compressed) = encoder.finish() {
                            let resp = AudioResponse::AudioData { data: compressed };
                            if let Err(e) = sender_clone.try_send(ClientResponse {
                                origin_plugin_id: 6,
                                status: ResponseStatus::Success,
                                message: None,
                                data: bincode::serialize(&resp).ok(),
                            }) {
                                if matches!(e, tokio::sync::mpsc::error::TrySendError::Full(_)) {
                                    tracing::warn!(
                                        "Audio transmission buffer full, dropping chunk"
                                    );
                                }
                            }
                        }
                    }
                    accumulator.clear();
                }
            }
        });

        std::thread::spawn(move || {
            let err_fn = |err| tracing::error!("An error occurred on the audio stream: {}", err);

            let stream = match sample_format {
                cpal::SampleFormat::F32 => {
                    let raw_tx = raw_tx.clone();
                    device.build_input_stream(
                        &stream_config,
                        move |data: &[f32], _: &cpal::InputCallbackInfo| {
                            let chunk_size = channels as usize * factor;
                            let divisor = chunk_size as f32;
                            let mut downmixed_bytes = Vec::with_capacity((data.len() / chunk_size) * 2);
                            for frame in data.chunks_exact(chunk_size) {
                                let avg: f32 = frame.iter().sum::<f32>() / divisor;
                                let sample_i16 = (avg.clamp(-1.0, 1.0) * 32767.0) as i16;
                                downmixed_bytes.extend_from_slice(&sample_i16.to_le_bytes());
                            }
                            let _ = raw_tx.send(downmixed_bytes);
                        },
                        err_fn,
                        None,
                    )
                }
                cpal::SampleFormat::I16 => {
                    let raw_tx = raw_tx.clone();
                    device.build_input_stream(
                        &stream_config,
                        move |data: &[i16], _: &cpal::InputCallbackInfo| {
                            let chunk_size = channels as usize * factor;
                            let divisor = chunk_size as i32;
                            let mut downmixed_bytes = Vec::with_capacity((data.len() / chunk_size) * 2);
                            for frame in data.chunks_exact(chunk_size) {
                                let avg: i32 = frame.iter().map(|&x| x as i32).sum::<i32>() / divisor;
                                downmixed_bytes.extend_from_slice(&(avg as i16).to_le_bytes());
                            }
                            let _ = raw_tx.send(downmixed_bytes);
                        },
                        err_fn,
                        None,
                    )
                }
                _ => {
                    let _ = sender.blocking_send(ClientResponse {
                        origin_plugin_id: 6,
                        status: ResponseStatus::Error,
                        message: Some("Unsupported audio format".to_string()),
                        data: None,
                    });
                    return;
                }
            };

            let stream = match stream {
                Ok(s) => s,
                Err(e) => {
                    tracing::error!("Failed to build audio stream: {}", e);
                    return;
                }
            };

            if stream.play().is_err() {
                return;
            }

            // Block thread until we are told to stop
            let _ = rx.recv();
            // Signal compressor thread to stop
            let _ = raw_tx.send(Vec::new());
        });

        *self.active_stream_tx.lock().unwrap() = Some(tx);
        self.streaming_flag
            .audio
            .store(true, std::sync::atomic::Ordering::SeqCst);

        Ok(bincode::serialize(&AudioResponse::StreamStarted {
            sample_rate: target_sample_rate,
            channels: 1, // Downmixed to Mono
            is_f32: false, // Converted to I16
        })?)
    }

    fn stop_stream(&self) -> Result<Vec<u8>> {
        if let Some(tx) = self.active_stream_tx.lock().unwrap().take() {
            let _ = tx.send(());
        }
        self.streaming_flag
            .audio
            .store(false, std::sync::atomic::Ordering::SeqCst);
        Ok(bincode::serialize(&AudioResponse::Stopped)?)
    }
}

#[async_trait]
impl Plugin for AudioPlugin {
    fn id(&self) -> u16 {
        6
    }

    fn name(&self) -> &'static str {
        "audio"
    }

    async fn handle_message(&self, _action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        let req: AudioAction = match bincode::deserialize(payload) {
            Ok(r) => r,
            Err(_) => return Ok(None),
        };

        let response_data = match req {
            AudioAction::EnumerateDevices => self.enumerate_devices()?,
            AudioAction::StartStream {
                device_name,
                is_input,
            } => self.start_stream(&device_name, is_input)?,
            AudioAction::StopStream => self.stop_stream()?,
        };

        Ok(Some(response_data))
    }
}
