use super::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use shared::models::audio::{AudioAction, AudioDevice, AudioResponse};
use shared::protocol::response::{ClientResponse, ResponseStatus};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

pub mod bench;

pub struct AudioRingBuffer {
    buffer: Vec<f32>,
    write_idx: usize,
    read_idx: usize,
    capacity: usize,
}

impl AudioRingBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: vec![0.0; capacity],
            write_idx: 0,
            read_idx: 0,
            capacity,
        }
    }

    pub fn write_f32(&mut self, data: &[f32], channels: usize) {
        let inv_channels = 1.0f32 / channels as f32;
        for frame in data.chunks_exact(channels) {
            let mono: f32 = frame.iter().sum::<f32>() * inv_channels;
            self.buffer[self.write_idx] = mono;
            self.write_idx = (self.write_idx + 1) % self.capacity;
        }
    }

    pub fn write_i16(&mut self, data: &[i16], channels: usize) {
        let inv_channels = 1.0f32 / channels as f32;
        for frame in data.chunks_exact(channels) {
            let mono = (frame.iter().map(|&x| x as i32).sum::<i32>() as f32 * inv_channels) / 32768.0;
            self.buffer[self.write_idx] = mono;
            self.write_idx = (self.write_idx + 1) % self.capacity;
        }
    }

    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let mut count = 0;
        for sample in out.iter_mut() {
            if self.read_idx == self.write_idx {
                break; // Empty
            }
            *sample = self.buffer[self.read_idx];
            self.read_idx = (self.read_idx + 1) % self.capacity;
            count += 1;
        }
        count
    }
}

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

        let config = match device.default_input_config().or_else(|_| device.default_output_config()) {
            Ok(c) => c,
            Err(e) => {
                return Ok(bincode::serialize(&AudioResponse::Error {
                    message: format!("Failed to get default config: {}", e),
                })?);
            }
        };

        let sample_rate = config.sample_rate().0;
        let channels = config.channels();
        let sample_format = config.sample_format();
        let stream_config: cpal::StreamConfig = config.into();

        // Standardized target parameters (16000 Hz Mono)
        let target_sample_rate = 16000;

        let ring_buffer = Arc::new(Mutex::new(AudioRingBuffer::new(65536)));
        let ring_buffer_clone = ring_buffer.clone();

        // Dedicated background thread for linear resampling, dynamic IIR low-pass filtering, accumulation, and Zlib encoding
        let (tx, rx) = std::sync::mpsc::channel();
        let sender_clone = sender.clone();
        
        std::thread::spawn(move || {
            use std::io::Write;
            
            let err_fn = |err| tracing::error!("An error occurred on the audio stream: {}", err);
            
            // Build the stream inside the spawned thread so cpal::Stream (which is !Send) stays entirely on this thread
            let ring_buffer_clone2 = ring_buffer_clone.clone();
            let stream = match sample_format {
                cpal::SampleFormat::F32 => {
                    device.build_input_stream(
                        &stream_config,
                        move |data: &[f32], _: &cpal::InputCallbackInfo| {
                            if !data.is_empty()
                                && let Ok(mut ring) = ring_buffer_clone2.lock() {
                                    ring.write_f32(data, channels as usize);
                                }
                        },
                        err_fn,
                        None,
                    )
                }
                cpal::SampleFormat::I16 => {
                    device.build_input_stream(
                        &stream_config,
                        move |data: &[i16], _: &cpal::InputCallbackInfo| {
                            if !data.is_empty()
                                && let Ok(mut ring) = ring_buffer_clone2.lock() {
                                    ring.write_i16(data, channels as usize);
                                }
                        },
                        err_fn,
                        None,
                    )
                }
                _ => {
                    let _ = sender_clone.blocking_send(ClientResponse {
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
                    let _ = sender_clone.blocking_send(ClientResponse {
                        origin_plugin_id: 6,
                        status: ResponseStatus::Error,
                        message: Some(format!("Failed to build stream: {}", e)),
                        data: None,
                    });
                    return;
                }
            };

            if stream.play().is_err() {
                tracing::error!("Failed to play stream");
                return;
            }
            
            // Dynamic IIR anti-aliasing filter coefficient (Cutoff = 7000Hz)
            let alpha = if target_sample_rate >= sample_rate {
                1.0f32
            } else {
                let cutoff = 7000.0f32;
                let w = 2.0 * std::f32::consts::PI * cutoff / sample_rate as f32;
                let alpha = w / (w + 1.0);
                alpha.clamp(0.0, 1.0)
            };

            let step = sample_rate as f64 / target_sample_rate as f64;
            let mut resample_phase = 0.0f64;
            let mut filter_state = 0.0f32;
            let mut local_samples = vec![0.0f32; 8192];
            let mut accumulator = Vec::new();

            let hpf_alpha = 0.944f32; // Cutoff ~150Hz at 16000Hz
            let mut hpf_state = 0.0f32;
            let mut prev_input = 0.0f32;

            let lpf_alpha = 0.58f32; // Cutoff ~3500Hz at 16000Hz
            let mut lpf_state = 0.0f32;

            let mut envelope = 0.0f32;
            let mut gate_gain = 0.0f32;

            loop {
                // Check for stop signal
                if rx.try_recv().is_ok() {
                    break;
                }

                let count = match ring_buffer_clone.lock() {
                    Ok(mut ring) => ring.read(&mut local_samples),
                    Err(_) => 0,
                };

                if count > 0 {
                    // 1. Dynamic Anti-Aliasing 1st-Order Low-Pass Filter
                    for sample in &mut local_samples[..count] {
                        filter_state = filter_state + alpha * (*sample - filter_state);
                        *sample = filter_state;
                    }

                    // 2. High-Quality Linear Resampler with DSP Processing (HPF, LPF, Noise Gate)
                    while resample_phase < count as f64 {
                        let idx = resample_phase as usize;
                        let frac = resample_phase - idx as f64;
                        let next_idx = (idx + 1).min(count - 1);
                        let raw_val = local_samples[idx] * (1.0 - frac as f32) + local_samples[next_idx] * frac as f32;
                        
                        // Apply HPF (High-Pass Filter) to remove low frequency hum/rumble
                        hpf_state = hpf_alpha * (hpf_state + raw_val - prev_input);
                        prev_input = raw_val;
                        
                        // Apply LPF (Low-Pass Filter) to remove high frequency hiss
                        lpf_state = lpf_state + lpf_alpha * (hpf_state - lpf_state);
                        let filtered_val = lpf_state;
                        
                        // Apply Noise Gate to suppress background noise when quiet
                        let decay = if filtered_val.abs() > envelope { 0.95f32 } else { 0.999f32 };
                        envelope = envelope * decay + filtered_val.abs() * (1.0 - decay);
                        
                        let target_gain = if envelope > 0.015f32 { 1.0f32 } else { 0.0f32 };
                        gate_gain = gate_gain + 0.01f32 * (target_gain - gate_gain);
                        let val = filtered_val * gate_gain;
                        
                        let val_i16 = (val.clamp(-1.0, 1.0) * 32767.0) as i16;
                        accumulator.extend_from_slice(&val_i16.to_le_bytes());
                        
                        resample_phase += step;
                    }
                    resample_phase -= count as f64;

                    // 3. Constant Frame Size Accumulation and Zlib Compression
                    while accumulator.len() >= 2048 {
                        let chunk: Vec<u8> = accumulator.drain(0..2048).collect();
                        let mut encoder =
                            flate2::write::ZlibEncoder::new(Vec::with_capacity(1024), flate2::Compression::fast());
                        if encoder.write_all(&chunk).is_ok()
                            && let Ok(compressed) = encoder.finish() {
                                let resp = AudioResponse::AudioData { data: compressed };
                                if let Err(e) = sender_clone.try_send(ClientResponse {
                                    origin_plugin_id: 6,
                                    status: ResponseStatus::Success,
                                    message: None,
                                    data: bincode::serialize(&resp).ok(),
                                })
                                    && matches!(e, tokio::sync::mpsc::error::TrySendError::Full(_)) {
                                        tracing::warn!("Audio transmission buffer full, dropping chunk");
                                    }
                            }
                    }
                } else {
                    // Small sleep to avoid high-frequency spinning when ring buffer is empty
                    std::thread::sleep(std::time::Duration::from_millis(15));
                }
            }

            // Flush remaining data in accumulator on shutdown
            if !accumulator.is_empty() {
                let mut encoder =
                    flate2::write::ZlibEncoder::new(Vec::with_capacity(1024), flate2::Compression::fast());
                if encoder.write_all(&accumulator).is_ok()
                    && let Ok(compressed) = encoder.finish() {
                        let resp = AudioResponse::AudioData { data: compressed };
                        let _ = sender_clone.try_send(ClientResponse {
                            origin_plugin_id: 6,
                            status: ResponseStatus::Success,
                            message: None,
                            data: bincode::serialize(&resp).ok(),
                        });
                    }
            }
            
            // Capture and drop stream here to stop and clean up the CPAL stream cleanly
            drop(stream);
        });

        *self.active_stream_tx.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
        self.streaming_flag
            .audio
            .store(true, std::sync::atomic::Ordering::SeqCst);

        Ok(bincode::serialize(&AudioResponse::StreamStarted {
            sample_rate: target_sample_rate,
            channels: 1,
            is_f32: false,
        })?)
    }

    fn stop_stream(&self) -> Result<Vec<u8>> {
        if let Some(tx) = self.active_stream_tx.lock().unwrap_or_else(|e| e.into_inner()).take() {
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
