#![cfg(target_os = "linux")]

use anyhow::Result;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::io::{Read, Write};
use std::thread;
use std::time::Duration;
use crate::plugins::remotedesktop::shared::yuv::Yuv420Planes;

pub struct VaapiEncoder {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<Vec<u8>>,
    width: u32,
    height: u32,
    fps: u32,
    bitrate: u32,
    codec: String,
}

impl VaapiEncoder {
    pub fn try_new(width: u32, height: u32, fps: u32, bitrate: u32) -> Result<Self> {
        // Try codecs in order of SOTA performance: vaapi -> nvenc -> libx264
        let codecs = vec!["vaapi", "nvenc", "libx264"];
        
        for codec in codecs {
            tracing::info!("Attempting to spawn FFmpeg hardware encoder using: {}", codec);
            match spawn_ffmpeg(width, height, fps, bitrate, codec) {
                Ok((child, stdin, rx)) => {
                    // Quick check to see if the process crashed immediately
                    thread::sleep(Duration::from_millis(50));
                    let mut child = child;
                    match child.try_wait() {
                        Ok(None) => {
                            tracing::info!("Successfully initialized SOTA FFmpeg encoder: {}", codec);
                            return Ok(Self {
                                child,
                                stdin,
                                rx,
                                width,
                                height,
                                fps,
                                bitrate,
                                codec: codec.to_string(),
                            });
                        }
                        _ => {
                            tracing::warn!("FFmpeg encoder {} exited immediately, trying fallback...", codec);
                            let _ = child.kill();
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to spawn FFmpeg encoder {}: {}, trying fallback...", codec, e);
                }
            }
        }
        
        anyhow::bail!("All FFmpeg hardware and software encoder fallbacks failed")
    }

    pub fn update_params(&mut self, quality: u8, fps: u8, width: u32, height: u32) -> Result<()> {
        let new_bitrate = crate::plugins::remotedesktop::shared::utils::quality_to_bitrate(quality, width as i32, height as i32);
        let new_fps = fps as u32;
        
        if self.width != width || self.height != height || self.fps != new_fps || self.bitrate != new_bitrate {
            tracing::info!(
                "Reinitializing FFmpeg encoder with new params: {}x{} @ {}fps, bitrate: {}",
                width, height, new_fps, new_bitrate
            );
            
            // Clean up existing process
            let _ = self.child.kill();
            let _ = self.child.wait();
            
            // Spawn new process with the same codec type
            let (child, stdin, rx) = spawn_ffmpeg(width, height, new_fps, new_bitrate, &self.codec)?;
            self.child = child;
            self.stdin = stdin;
            self.rx = rx;
            self.width = width;
            self.height = height;
            self.fps = new_fps;
            self.bitrate = new_bitrate;
        }
        
        Ok(())
    }

    pub fn encode(&mut self, yuv: &Yuv420Planes, is_keyframe: bool) -> Result<(Vec<u8>, bool)> {
        // Formulate NV12 frame buffer
        let nv12_frame = yuv_to_nv12(yuv);
        
        // Write frame to FFmpeg stdin
        if let Err(e) = self.stdin.write_all(&nv12_frame) {
            tracing::error!("Failed to write frame to FFmpeg stdin: {}", e);
            anyhow::bail!("FFmpeg stdin write error: {}", e);
        }
        let _ = self.stdin.flush();
        
        // Read encoded frame from stdout channel (wait up to 100ms)
        match self.rx.recv_timeout(Duration::from_millis(100)) {
            Ok(frame) => {
                // Determine if this frame is a keyframe (Annex B start codes followed by SPS NAL unit)
                let is_key = detect_keyframe(&frame);
                Ok((frame, is_key))
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                tracing::warn!("FFmpeg encode timed out");
                Ok((Vec::new(), false))
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                anyhow::bail!("FFmpeg reader thread disconnected")
            }
        }
    }
}

impl Drop for VaapiEncoder {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn_ffmpeg(width: u32, height: u32, fps: u32, bitrate: u32, codec: &str) -> Result<(Child, ChildStdin, Receiver<Vec<u8>>)> {
    let mut args = vec![
        "-f".to_string(), "rawvideo".to_string(),
        "-pix_fmt".to_string(), "nv12".to_string(),
        "-s:v".to_string(), format!("{}x{}", width, height),
        "-r".to_string(), format!("{}", fps),
        "-i".to_string(), "-".to_string(),
    ];
    
    match codec {
        "vaapi" => {
            let device = if std::path::Path::new("/dev/dri/renderD128").exists() {
                Some("/dev/dri/renderD128")
            } else if std::path::Path::new("/dev/dri/card0").exists() {
                Some("/dev/dri/card0")
            } else {
                None
            };
            
            if let Some(dev) = device {
                args.extend(vec![
                    "-vaapi_device".to_string(), dev.to_string(),
                    "-vf".to_string(), "format=nv12,hwupload".to_string(),
                ]);
            } else {
                args.extend(vec![
                    "-vf".to_string(), "format=nv12,hwupload".to_string(),
                ]);
            }
            
            args.extend(vec![
                "-c:v".to_string(), "h264_vaapi".to_string(),
                "-bf".to_string(), "0".to_string(),
                "-profile:v".to_string(), "57".to_string(), // Constrained Baseline Profile
            ]);
        }
        "nvenc" => {
            args.extend(vec![
                "-c:v".to_string(), "h264_nvenc".to_string(),
                "-preset".to_string(), "p1".to_string(),
                "-tune".to_string(), "ull".to_string(),
                "-zerolatency".to_string(), "1".to_string(),
                "-bf".to_string(), "0".to_string(),
                "-profile:v".to_string(), "baseline".to_string(),
            ]);
        }
        _ => { // libx264 software fallback
            args.extend(vec![
                "-c:v".to_string(), "libx264".to_string(),
                "-preset".to_string(), "ultrafast".to_string(),
                "-tune".to_string(), "zerolatency".to_string(),
                "-bf".to_string(), "0".to_string(),
                "-profile:v".to_string(), "baseline".to_string(),
            ]);
        }
    }
    
    args.extend(vec![
        "-b:v".to_string(), format!("{}", bitrate),
        "-forced-idr".to_string(), "1".to_string(),
        "-f".to_string(), "h264".to_string(),
        "-".to_string(),
    ]);
    
    let mut child = Command::new("ffmpeg")
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
        
    let stdin = child.stdin.take().ok_or_else(|| anyhow::anyhow!("Failed to open stdin"))?;
    let stdout = child.stdout.take().ok_or_else(|| anyhow::anyhow!("Failed to open stdout"))?;
    
    let (tx, rx) = channel();
    
    thread::spawn(move || {
        parse_h264_stream(stdout, tx);
    });
    
    Ok((child, stdin, rx))
}

fn yuv_to_nv12(yuv: &Yuv420Planes) -> Vec<u8> {
    let w = yuv.width;
    let h = yuv.height;
    let mut nv12 = vec![0u8; w * h * 3 / 2];
    
    // Copy Y plane
    let y_plane = yuv.y();
    let copy_y_len = std::cmp::min(y_plane.len(), w * h);
    nv12[..copy_y_len].copy_from_slice(&y_plane[..copy_y_len]);
    
    // Interleave U and V planes
    let u_plane = yuv.u();
    let v_plane = yuv.v();
    let uv_start = w * h;
    let uv_len = w * h / 4;
    
    let limit = std::cmp::min(std::cmp::min(u_plane.len(), v_plane.len()), uv_len);
    for i in 0..limit {
        nv12[uv_start + i * 2] = u_plane[i];
        nv12[uv_start + i * 2 + 1] = v_plane[i];
    }
    
    nv12
}

fn parse_h264_stream<R: Read>(mut reader: R, tx: std::sync::mpsc::Sender<Vec<u8>>) {
    let mut buffer = Vec::with_capacity(256 * 1024);
    let mut temp = [0u8; 8192];
    
    loop {
        match reader.read(&mut temp) {
            Ok(0) => break, // EOF
            Ok(n) => {
                buffer.extend_from_slice(&temp[..n]);
                
                // Extract completed frames
                while let Some((frame, remaining)) = find_next_frame(&buffer) {
                    if !frame.is_empty() {
                        let _ = tx.send(frame);
                    }
                    buffer = remaining;
                }
            }
            Err(_) => break,
        }
    }
}

fn find_next_frame(buffer: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let first_idx = find_start_code(buffer, 0)?;
    let mut search_pos = first_idx + 3;
    
    while let Some(next_idx) = find_start_code(buffer, search_pos) {
        let header_pos = if buffer[next_idx] == 0 {
            next_idx + 4
        } else {
            next_idx + 3
        };
        
        if header_pos < buffer.len() {
            let nal_type = buffer[header_pos] & 0x1F;
            if nal_type == 7 || nal_type == 1 || nal_type == 9 {
                let frame = buffer[first_idx..next_idx].to_vec();
                let remaining = buffer[next_idx..].to_vec();
                return Some((frame, remaining));
            }
        }
        search_pos = next_idx + 3;
    }
    None
}

fn find_start_code(buffer: &[u8], start: usize) -> Option<usize> {
    if buffer.len() < start + 3 {
        return None;
    }
    for i in start..=buffer.len() - 3 {
        if buffer[i] == 0 && buffer[i+1] == 0 {
            if buffer[i+2] == 1 {
                return Some(i);
            }
            if i + 3 < buffer.len() && buffer[i+2] == 0 && buffer[i+3] == 1 {
                return Some(i);
            }
        }
    }
    None
}

fn detect_keyframe(frame: &[u8]) -> bool {
    let mut pos = 0;
    while let Some(idx) = find_start_code(frame, pos) {
        let header_pos = if frame[idx] == 0 {
            idx + 4
        } else {
            idx + 3
        };
        if header_pos < frame.len() {
            let nal_type = frame[header_pos] & 0x1F;
            if nal_type == 7 || nal_type == 5 {
                return true;
            }
        }
        pos = idx + 3;
    }
    false
}
