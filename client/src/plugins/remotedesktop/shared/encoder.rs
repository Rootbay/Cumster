use anyhow::Result;
use crate::plugins::remotedesktop::shared::yuv::Yuv420Planes;

pub struct UniversalEncoder {
    #[cfg(windows)]
    inner: crate::plugins::remotedesktop::windows::mf_encoder::MfEncoder,
    #[cfg(target_os = "linux")]
    inner: LinuxEncoder,
    #[cfg(target_os = "macos")]
    inner: openh264::encoder::Encoder,
    #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
    inner: (),
}

#[cfg(target_os = "linux")]
pub enum LinuxEncoder {
    Vaapi(crate::plugins::remotedesktop::linux::vaapi::VaapiEncoder),
    OpenH264(openh264::encoder::Encoder),
}

impl UniversalEncoder {
    pub fn try_new(width: u32, height: u32, fps: u32, bitrate: u32) -> Result<Self> {
        #[cfg(windows)]
        {
            let inner = crate::plugins::remotedesktop::windows::mf_encoder::MfEncoder::try_new(
                width,
                height,
                fps,
                bitrate,
            )?;
            Ok(Self { inner })
        }
        #[cfg(target_os = "linux")]
        {
            // Attempt to initialize VA-API / NVENC hardware video encoder first
            match crate::plugins::remotedesktop::linux::vaapi::VaapiEncoder::try_new(width, height, fps, bitrate) {
                Ok(vaapi) => {
                    tracing::info!("Using Linux VA-API/NVENC hardware encoder");
                    Ok(Self { inner: LinuxEncoder::Vaapi(vaapi) })
                }
                Err(e) => {
                    tracing::warn!("Failed to initialize Linux hardware encoder ({}), falling back to software OpenH264 CPU encoder", e);
                    let threads = std::thread::available_parallelism()
                        .map(|n| n.get())
                        .unwrap_or(4)
                        .min(8) as u16;
                    let config = openh264::encoder::EncoderConfig::new()
                        .set_bitrate_bps(bitrate)
                        .max_frame_rate(fps as f32)
                        .rate_control_mode(openh264::encoder::RateControlMode::Timestamp)
                        .usage_type(openh264::encoder::UsageType::ScreenContentRealTime)
                        .enable_skip_frame(true)
                        .set_multiple_thread_idc(threads);
                    let api = openh264::OpenH264API::from_source();
                    let openh264_enc = openh264::encoder::Encoder::with_api_config(api, config)?;
                    Ok(Self { inner: LinuxEncoder::OpenH264(openh264_enc) })
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            let threads = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
                .min(8) as u16;
            let config = openh264::encoder::EncoderConfig::new()
                .set_bitrate_bps(bitrate)
                .max_frame_rate(fps as f32)
                .rate_control_mode(openh264::encoder::RateControlMode::Timestamp)
                .usage_type(openh264::encoder::UsageType::ScreenContentRealTime)
                .enable_skip_frame(true)
                .set_multiple_thread_idc(threads);
            let api = openh264::OpenH264API::from_source();
            let openh264_enc = openh264::encoder::Encoder::with_api_config(api, config)?;
            Ok(Self { inner: openh264_enc })
        }
        #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
        {
            anyhow::bail!("Video encoding only supported on Windows, Linux, and macOS")
        }
    }

    pub fn update_params(&mut self, quality: u8, fps: u8, width: u32, height: u32) -> Result<()> {
        let new_bitrate = crate::plugins::remotedesktop::shared::utils::quality_to_bitrate(quality, width as i32, height as i32);
        #[cfg(windows)]
        {
            let _ = self.inner.set_bitrate(new_bitrate);
        }
        #[cfg(target_os = "linux")]
        {
            match &mut self.inner {
                LinuxEncoder::Vaapi(vaapi) => {
                    let _ = vaapi.update_params(quality, fps, width, height);
                }
                LinuxEncoder::OpenH264(openh264) => {
                    unsafe {
                        let raw = openh264.raw_api();
                        let mut bitrate_val: i32 = new_bitrate as i32;
                        let _ = raw.set_option(8, std::ptr::addr_of_mut!(bitrate_val).cast());
                        let mut fps_val: f32 = f32::from(fps);
                        let _ = raw.set_option(6, std::ptr::addr_of_mut!(fps_val).cast());
                    }
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            unsafe {
                let raw = self.inner.raw_api();
                let mut bitrate_val: i32 = new_bitrate as i32;
                let _ = raw.set_option(8, std::ptr::addr_of_mut!(bitrate_val).cast());
                let mut fps_val: f32 = f32::from(fps);
                let _ = raw.set_option(6, std::ptr::addr_of_mut!(fps_val).cast());
            }
        }
        #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
        {
            let _ = new_bitrate;
            let _ = quality;
            let _ = fps;
            let _ = width;
            let _ = height;
        }
        Ok(())
    }

    pub fn prefers_nv12(&self) -> bool {
        #[cfg(windows)]
        {
            self.inner.prefers_nv12()
        }
        #[cfg(target_os = "linux")]
        {
            match &self.inner {
                LinuxEncoder::Vaapi(_) => true,
                LinuxEncoder::OpenH264(_) => false,
            }
        }
        #[cfg(target_os = "macos")]
        {
            false
        }
        #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
        {
            false
        }
    }

    pub fn encode(&mut self, yuv_planes: &Yuv420Planes, is_keyframe: bool) -> Result<(Vec<u8>, bool)> {
        #[cfg(windows)]
        {
            self.inner.encode(yuv_planes, is_keyframe)
        }
        #[cfg(target_os = "linux")]
        {
            match &mut self.inner {
                LinuxEncoder::Vaapi(vaapi) => {
                    vaapi.encode(yuv_planes, is_keyframe)
                }
                LinuxEncoder::OpenH264(openh264) => {
                    if is_keyframe {
                        openh264.force_intra_frame();
                    }
                    openh264.encode(yuv_planes).map(|bitstream| {
                        let actual_frame_type = bitstream.frame_type();
                        let actual_is_keyframe = actual_frame_type == openh264::encoder::FrameType::IDR
                            || actual_frame_type == openh264::encoder::FrameType::I;
                        let mut temp_buf = Vec::new();
                        bitstream.write_vec(&mut temp_buf);
                        (temp_buf, actual_is_keyframe)
                    })
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            if is_keyframe {
                self.inner.force_intra_frame();
            }
            self.inner.encode(yuv_planes).map(|bitstream| {
                let actual_frame_type = bitstream.frame_type();
                let actual_is_keyframe = actual_frame_type == openh264::encoder::FrameType::IDR
                    || actual_frame_type == openh264::encoder::FrameType::I;
                let mut temp_buf = Vec::new();
                bitstream.write_vec(&mut temp_buf);
                (temp_buf, actual_is_keyframe)
            })
        }
        #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
        {
            let _ = yuv_planes;
            let _ = is_keyframe;
            anyhow::bail!("Video encoding only supported on Windows, Linux, and macOS")
        }
    }
}
