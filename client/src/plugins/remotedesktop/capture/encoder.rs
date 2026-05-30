use anyhow::Result;
use crate::plugins::remotedesktop::yuv::Yuv420Planes;

pub struct UniversalEncoder {
    #[cfg(windows)]
    inner: crate::plugins::remotedesktop::mf_encoder::MfEncoder,
    #[cfg(not(windows))]
    inner: openh264::encoder::Encoder,
}

impl UniversalEncoder {
    pub fn try_new(width: u32, height: u32, fps: u32, bitrate: u32) -> Result<Self> {
        #[cfg(windows)]
        {
            let inner = crate::plugins::remotedesktop::mf_encoder::MfEncoder::try_new(
                width,
                height,
                fps,
                bitrate,
            )?;
            Ok(Self { inner })
        }
        #[cfg(not(windows))]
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
            let inner = openh264::encoder::Encoder::with_api_config(api, config)?;
            Ok(Self { inner })
        }
    }

    pub fn update_params(&mut self, quality: u8, fps: u8, width: u32, height: u32) -> Result<()> {
        let new_bitrate = super::utils::quality_to_bitrate(quality, width as i32, height as i32);
        #[cfg(windows)]
        {
            let _ = self.inner.set_bitrate(new_bitrate);
        }
        #[cfg(not(windows))]
        unsafe {
            let raw = self.inner.raw_api();
            let mut bitrate_val: i32 = new_bitrate as i32;
            let _ = raw.set_option(8, std::ptr::addr_of_mut!(bitrate_val).cast());
            let mut fps_val: f32 = f32::from(fps);
            let _ = raw.set_option(6, std::ptr::addr_of_mut!(fps_val).cast());
        }
        Ok(())
    }

    pub fn prefers_nv12(&self) -> bool {
        #[cfg(windows)]
        {
            self.inner.prefers_nv12()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    pub fn encode(&mut self, yuv_planes: &Yuv420Planes, is_keyframe: bool) -> Result<(Vec<u8>, bool)> {
        #[cfg(windows)]
        {
            self.inner.encode(yuv_planes, is_keyframe)
        }
        #[cfg(not(windows))]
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
    }
}
