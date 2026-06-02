use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use openh264::formats::YUVSource;
use windows::core::{ComInterface, GUID};
use windows::Win32::Media::MediaFoundation::{
        MFStartup, MFCreateMediaType, MFCreateSample, MFCreateMemoryBuffer,
    IMFTransform, IMFMediaType, IMFSample, IMFMediaBuffer,
    MFTEnumEx, IMFActivate, MFT_OUTPUT_DATA_BUFFER, MFT_REGISTER_TYPE_INFO,
    MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER,
    MFT_ENUM_FLAG_SYNCMFT, MFT_ENUM_FLAG_LOCALMFT,
    ICodecAPI, MFT_ENUM_FLAG, MFT_INPUT_STREAM_INFO,
    MFCalculateImageSize, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CLSCTX_INPROC_SERVER, CoTaskMemFree,
};
use windows::Win32::System::Variant::{VARIANT, VT_UI4, VT_BOOL};

// ─── Manual GUID Constants for Maximum Compatibility ───
pub const CLSID_CMSH264_ENCODER_MFT: GUID = GUID::from_u128(0x6ca50344_051a_4ded_9779_a43305165e35);

pub const MF_MT_MAJOR_TYPE: GUID = GUID::from_u128(0x48eba18e_f8c9_4687_bf11_0a74c9f96a8f);
pub const MF_MT_SUBTYPE: GUID = GUID::from_u128(0xf7e34c9a_42e8_4714_b74b_cb29d72c35e5);
pub const MF_MT_FRAME_SIZE: GUID = GUID::from_u128(0x1652c33d_d6b2_4012_b834_72030849a37d);
pub const MF_MT_FRAME_RATE: GUID = GUID::from_u128(0xc459a2e8_3d2c_4e44_b132_fee5156c7bb0);
pub const MF_MT_PIXEL_ASPECT_RATIO: GUID = GUID::from_u128(0xc6376a1e_8d0a_4027_be45_6d9a0ad39bb6);
pub const MF_MT_INTERLACE_MODE: GUID = GUID::from_u128(0xe2724bb8_e676_4806_b4b2_a8d6efb44ccd);
pub const MF_MT_AVG_BITRATE: GUID = GUID::from_u128(0x20332624_fb0d_4d9e_bd0d_cbf6786c102e);
pub const MF_MT_MPEG2_PROFILE: GUID = GUID::from_u128(0xad76a80b_2d5c_4e0b_b375_64e520137036);
pub const MF_MT_DEFAULT_STRIDE: GUID = GUID::from_u128(0x644b4e48_1e02_4516_b0eb_c01ca9d49ac6);

pub const MFMEDIA_TYPE_VIDEO: GUID = GUID::from_u128(0x73646976_0000_0010_8000_00aa00389b71);
pub const MFVIDEO_FORMAT_H264: GUID = GUID::from_u128(0x34363248_0000_0010_8000_00aa00389b71);
pub const MFVIDEO_FORMAT_IYUV: GUID = GUID::from_u128(0x56555949_0000_0010_8000_00aa00389b71);
pub const MFVIDEO_FORMAT_NV12: GUID = GUID::from_u128(0x3231564e_0000_0010_8000_00aa00389b71);

pub const CODECAPI_AVENC_COMMON_RATE_CONTROL_MODE: GUID = GUID::from_u128(0x1c0608e1_d047_49e5_9502_132a554d821c);
pub const CODECAPI_AVENC_COMMON_MEAN_BIT_RATE: GUID = GUID::from_u128(0xf6822262_d776_4861_82b5_144211d88a6e);
pub const CODECAPI_AVENC_VIDEO_FORCE_KEY_FRAME: GUID = GUID::from_u128(0x398c1b98_8353_475a_9ef2_8f265d260345);
pub const CODECAPI_AVLOW_LATENCY_MODE: GUID = GUID::from_u128(0x9c27891a_ed7a_40e1_88e8_b22727a024ee);
pub const CODECAPI_AVENC_H264_CABAC_ENABLE: GUID = GUID::from_u128(0xee6c12cc_b61f_44fa_8c65_14674a620857);
pub const CODECAPI_AVENC_COMMON_QUALITY_VS_SPEED: GUID = GUID::from_u128(0xabdb1b1a_ed7a_40e1_88e8_b22727a024ee);

pub const MFSAMPLE_EXTENSION_CLEAN_POINT: GUID = GUID::from_u128(0x9cdf01d8_a0f0_43ba_b077_eaa06cbd728a);
pub const MFT_FRIENDLY_NAME_ATTRIBUTE: GUID = GUID::from_u128(0x31406525_7484_457e_8a9a_8a2d3d02d0cf);
pub const MF_TRANSFORM_ASYNC_UNLOCK: GUID = GUID::from_u128(0xe5666d6b_3422_4eb6_a421_da7db1f8e207);
pub const MF_TRANSFORM_ASYNC: GUID = GUID::from_u128(0xf81a699a_649a_497d_8c73_29f8fed6ad7a);

// Guard to ensure MFStartup / MFShutdown are called once and matched correctly
static MF_INITIALIZED: AtomicBool = AtomicBool::new(false);

fn startup_media_foundation() -> Result<(), windows::core::Error> {
    if !MF_INITIALIZED.load(Ordering::Acquire) {
        unsafe {
            // MF_VERSION = 0x00020070 (standard Windows 10/11 version)
            MFStartup(0x00020070, 0)?;
        }
        MF_INITIALIZED.store(true, Ordering::Release);
        tracing::debug!("Media Foundation initialized successfully");
    }
    Ok(())
}

pub enum MfEncoder {
    MediaFoundation {
        transform: IMFTransform,
        width: u32,
        height: u32,
        fps: u32,
        bitrate: u32,
        frame_count: u64,
    },
    OpenH264 {
        encoder: Box<openh264::encoder::Encoder>,
        width: u32,
        height: u32,
        fps: u32,
        bitrate: u32,
        frame_count: u64,
    },
}

impl MfEncoder {
    fn setup_transform(
        transform: &IMFTransform,
        width: u32,
        height: u32,
        fps: u32,
        bitrate: u32,
    ) -> Result<(), windows::core::Error> {
        unsafe {
            let aligned_width = (width + 15) & !15;
            let aligned_height = (height + 15) & !15;

            // Unlock asynchronous processing for hardware MFTs to bypass MF_E_TRANSFORM_ASYNC_LOCKED (0xC00D6D77)
            tracing::debug!("[setup_transform] Step 1: Unlock async processing");
            if let Ok(attributes) = transform.GetAttributes() {
                let _ = attributes.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
            }
 
            // Query ICodecAPI and set settings
            tracing::debug!("[setup_transform] Step 2: Query ICodecAPI");
            if let Ok(codec_api) = transform.cast::<ICodecAPI>() {
                // Enable Low Latency mode
                let mut low_latency = VARIANT::default();
                (*low_latency.Anonymous.Anonymous).vt = VT_BOOL;
                (*low_latency.Anonymous.Anonymous).Anonymous.boolVal = windows::Win32::Foundation::VARIANT_BOOL(-1); // -1 is VARIANT_TRUE in Win32
                if let Err(e) = codec_api.SetValue(&CODECAPI_AVLOW_LATENCY_MODE, &low_latency) {
                    tracing::warn!("CodecAPI: Failed to set low latency: 0x{:08X}", e.code().0);
                }
 
                // Set Rate Control Mode to CBR (0)
                let mut rc_mode = VARIANT::default();
                (*rc_mode.Anonymous.Anonymous).vt = VT_UI4;
                (*rc_mode.Anonymous.Anonymous).Anonymous.ulVal = 0;
                if let Err(e) = codec_api.SetValue(&CODECAPI_AVENC_COMMON_RATE_CONTROL_MODE, &rc_mode) {
                    tracing::warn!("CodecAPI: Failed to set rate control mode: 0x{:08X}", e.code().0);
                }
 
                // Set initial bitrate
                let mut bitrate_val = VARIANT::default();
                (*bitrate_val.Anonymous.Anonymous).vt = VT_UI4;
                (*bitrate_val.Anonymous.Anonymous).Anonymous.ulVal = bitrate;
                if let Err(e) = codec_api.SetValue(&CODECAPI_AVENC_COMMON_MEAN_BIT_RATE, &bitrate_val) {
                    tracing::warn!("CodecAPI: Failed to set mean bitrate: 0x{:08X}", e.code().0);
                }

                // Enable CABAC (extremely high compression efficiency, saves 10-15% bandwidth)
                let mut cabac = VARIANT::default();
                (*cabac.Anonymous.Anonymous).vt = VT_BOOL;
                (*cabac.Anonymous.Anonymous).Anonymous.boolVal = windows::Win32::Foundation::VARIANT_BOOL(-1);
                if let Err(e) = codec_api.SetValue(&CODECAPI_AVENC_H264_CABAC_ENABLE, &cabac) {
                    tracing::warn!("CodecAPI: Failed to set CABAC: 0x{:08X}", e.code().0);
                }

                // Set Quality Vs Speed to 75 (prioritizes high image quality for text details)
                let mut qvs = VARIANT::default();
                (*qvs.Anonymous.Anonymous).vt = VT_UI4;
                (*qvs.Anonymous.Anonymous).Anonymous.ulVal = 75;
                if let Err(e) = codec_api.SetValue(&CODECAPI_AVENC_COMMON_QUALITY_VS_SPEED, &qvs) {
                    tracing::warn!("CodecAPI: Failed to set QualityVsSpeed: 0x{:08X}", e.code().0);
                }
            }
 
            // Negotiate media types
            tracing::debug!("[setup_transform] Step 3: Create clean output type from scratch");
            let output_type: IMFMediaType = MFCreateMediaType()?;
 
            tracing::debug!("[setup_transform] Step 4: Set attributes on output_type");
            output_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMEDIA_TYPE_VIDEO)?;
            output_type.SetGUID(&MF_MT_SUBTYPE, &MFVIDEO_FORMAT_H264)?;
            output_type.SetUINT64(&MF_MT_FRAME_SIZE, ((aligned_width as u64) << 32) | (aligned_height as u64))?;
            output_type.SetUINT64(&MF_MT_FRAME_RATE, ((fps as u64) << 32) | 1)?;
            output_type.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?; // Set the average bitrate
            output_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)?;
            output_type.SetUINT32(&MF_MT_INTERLACE_MODE, 2)?; // 2 = MFVideoInterlace_Progressive
            output_type.SetUINT32(&MF_MT_MPEG2_PROFILE, 100)?; // 100 = eAVEncH264VProfile_High (High Profile for crisp text)
 
            let input_type: IMFMediaType = MFCreateMediaType()?;
            tracing::debug!("[setup_transform] Step 5: Set attributes on input_type");
            input_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMEDIA_TYPE_VIDEO)?;
            input_type.SetGUID(&MF_MT_SUBTYPE, &MFVIDEO_FORMAT_NV12)?;
            input_type.SetUINT64(&MF_MT_FRAME_SIZE, ((aligned_width as u64) << 32) | (aligned_height as u64))?;
            input_type.SetUINT64(&MF_MT_FRAME_RATE, ((fps as u64) << 32) | 1)?;
            input_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)?;
            input_type.SetUINT32(&MF_MT_INTERLACE_MODE, 2)?;
            input_type.SetUINT32(&MF_MT_DEFAULT_STRIDE, aligned_width)?;
 
            // Negotiate media types in the standard recommended order (OutputType first, then InputType)
            tracing::debug!("[setup_transform] Step 6: SetOutputType");
            let mut set_output_res = transform.SetOutputType(0, &output_type, 0);
            if set_output_res.is_err() {
                tracing::warn!("[setup_transform] SetOutputType failed with High profile (100). Trying Main profile (77)...");
                let _ = output_type.SetUINT32(&MF_MT_MPEG2_PROFILE, 77);
                set_output_res = transform.SetOutputType(0, &output_type, 0);
            }
            if set_output_res.is_err() {
                tracing::warn!("[setup_transform] SetOutputType failed with Main profile (77). Trying Baseline profile (66)...");
                let _ = output_type.SetUINT32(&MF_MT_MPEG2_PROFILE, 66);
                set_output_res = transform.SetOutputType(0, &output_type, 0);
            }
            if set_output_res.is_err() {
                tracing::warn!("[setup_transform] SetOutputType failed with Baseline profile. Trying without profile attribute...");
                let _ = output_type.DeleteItem(&MF_MT_MPEG2_PROFILE);
                set_output_res = transform.SetOutputType(0, &output_type, 0);
            }
            if let Err(e) = set_output_res {
                tracing::error!("[setup_transform] SetOutputType failed: HRESULT 0x{:08X}", e.code().0);
                return Err(e);
            }
             
            tracing::debug!("[setup_transform] Step 7: SetInputType");
            if let Err(e) = transform.SetInputType(0, &input_type, 0) {
                tracing::error!("[setup_transform] SetInputType failed: HRESULT 0x{:08X}", e.code().0);
                return Err(e);
            }
 
            // Send streaming startup messages to notify H.264 MFT to accept input
            let _ = transform.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
            let _ = transform.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
        }
        tracing::debug!("[setup_transform] Success!");
        Ok(())
    }

    pub fn try_new(width: u32, height: u32, fps: u32, bitrate: u32) -> Result<Self> {
        let _ = startup_media_foundation();

        let mut enumerated_transforms: Vec<IMFTransform> = Vec::new();

        // 1. Dynamically Enumerate and attempt to instantiate all H.264 Video Encoders on the system
        unsafe {
            let output_type_info = MFT_REGISTER_TYPE_INFO {
                guidMajorType: MFMEDIA_TYPE_VIDEO,
                guidSubtype: MFVIDEO_FORMAT_H264,
            };

            let mut activate_ptrs: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count = 0u32;

            // Broader flags: only query synchronous hardware/software transforms compatible with our synchronous model
            let flags = MFT_ENUM_FLAG_SYNCMFT.0 
                      | MFT_ENUM_FLAG_HARDWARE.0 
                      | MFT_ENUM_FLAG_LOCALMFT.0 
                      | MFT_ENUM_FLAG_SORTANDFILTER.0;

            let hr = MFTEnumEx(
                MFT_CATEGORY_VIDEO_ENCODER,
                MFT_ENUM_FLAG(flags),
                None,
                Some(&output_type_info),
                &mut activate_ptrs,
                &mut count,
            );

            if hr.is_ok() && count > 0 && !activate_ptrs.is_null() {
                let slice = std::slice::from_raw_parts(activate_ptrs, count as usize);
                for i in 0..count as usize {
                    if let Some(activate) = &slice[i] {
                        let mut is_async = false;
                        if let Ok(async_val) = activate.GetUINT32(&MF_TRANSFORM_ASYNC)
                            && async_val != 0 {
                                is_async = true;
                            }

                        let mut friendly_name = String::new();
                        let mut pwsz = windows::core::PWSTR::null();
                        let mut length = 0u32;
                        if activate.GetAllocatedString(&MFT_FRIENDLY_NAME_ATTRIBUTE, &mut pwsz, &mut length).is_ok()
                            && !pwsz.is_null() {
                                if let Ok(name_str) = pwsz.to_string() {
                                    friendly_name = name_str;
                                }
                                CoTaskMemFree(Some(pwsz.0 as *const _));
                            }

                        tracing::debug!("Enumerated H.264 Encoder: {} | async={}", friendly_name, is_async);

                        if is_async {
                            tracing::debug!("Skipping asynchronous hardware encoder: {}", friendly_name);
                            continue;
                        }

                        if let Ok(t) = activate.ActivateObject::<IMFTransform>() {
                            enumerated_transforms.push(t);
                        }
                    }
                }

                // Properly clean up/release activators
                for i in 0..count as usize {
                    let _ = std::mem::take(&mut *activate_ptrs.add(i));
                }
                CoTaskMemFree(Some(activate_ptrs as *const _));
            }
        }

        let mut transform: Option<IMFTransform> = None;

        // Try to configure and use the enumerated encoders
        for mft_t in enumerated_transforms {
            tracing::debug!("Attempting to configure H.264 MFT from system enumeration...");
            match Self::setup_transform(&mft_t, width, height, fps, bitrate) {
                Ok(()) => {
                    tracing::debug!("Successfully configured H.264 MFT!");
                    let mut stream_info = MFT_INPUT_STREAM_INFO::default();
                    if unsafe { mft_t.GetInputStreamInfo(0, &mut stream_info) }.is_ok() {
                        tracing::debug!("MFT INPUT STREAM REQUIREMENTS: cbSize={}, cbAlignment={}", stream_info.cbSize, stream_info.cbAlignment);
                    }
                    transform = Some(mft_t);
                    break;
                }
                Err(e) => {
                    tracing::warn!("Failed to configure H.264 MFT: HRESULT 0x{:08X}", e.code().0);
                }
            }
        }

        // 2. Fall back to standard Microsoft H.264 software encoder MFT directly if enumeration failed
        let transform = match transform {
            Some(t) => Some(t),
            None => {
                tracing::warn!("No enumerated H.264 MFT succeeded. Trying CoCreateInstance of Microsoft H.264 software MFT.");
                match unsafe {
                    CoCreateInstance(
                        &CLSID_CMSH264_ENCODER_MFT,
                        None,
                        CLSCTX_INPROC_SERVER,
                    )
                } {
                    Ok(sw_t) => {
                        match Self::setup_transform(&sw_t, width, height, fps, bitrate) {
                            Ok(()) => {
                                tracing::debug!("Successfully configured Microsoft H.264 software MFT fallback.");
                                Some(sw_t)
                            }
                            Err(e) => {
                                tracing::warn!("Failed to configure Microsoft H.264 software MFT: HRESULT 0x{:08X}", e.code().0);
                                None
                            }
                        }
                    }
                    Err(e) => {
                        tracing::warn!("Failed to create Microsoft H.264 software MFT instance: HRESULT 0x{:08X}", e.code().0);
                        None
                    }
                }
            }
        };

        if let Some(t) = transform {
            Ok(Self::MediaFoundation {
                transform: t,
                width,
                height,
                fps,
                bitrate,
                frame_count: 0,
            })
        } else {
            tracing::warn!("Media Foundation H.264 encoders completely unavailable. Falling back to software OpenH264 CPU encoder.");
            let threads = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
                .min(8) as u16;
            let config = openh264::encoder::EncoderConfig::new()
                .set_bitrate_bps(bitrate)
                .max_frame_rate(fps as f32)
                .rate_control_mode(openh264::encoder::RateControlMode::Timestamp)
                .usage_type(openh264::encoder::UsageType::CameraVideoRealTime)
                .enable_skip_frame(true)
                .set_multiple_thread_idc(threads);
            let api = openh264::OpenH264API::from_source();
            let encoder = openh264::encoder::Encoder::with_api_config(api, config)?;
            
            tracing::debug!("Successfully initialized software OpenH264 CPU encoder fallback.");
            Ok(Self::OpenH264 {
                encoder: Box::new(encoder),
                width,
                height,
                fps,
                bitrate,
                frame_count: 0,
            })
        }
    }

    pub fn prefers_nv12(&self) -> bool {
        matches!(self, Self::MediaFoundation { .. })
    }

    pub fn set_bitrate(&mut self, bitrate: u32) -> Result<()> {
        match self {
            Self::MediaFoundation { transform, bitrate: current_bitrate, .. } => {
                if *current_bitrate == bitrate {
                    return Ok(());
                }
                *current_bitrate = bitrate;
                if let Ok(codec_api) = transform.cast::<ICodecAPI>() {
                    unsafe {
                        let mut bitrate_val = VARIANT::default();
                        (*bitrate_val.Anonymous.Anonymous).vt = VT_UI4;
                        (*bitrate_val.Anonymous.Anonymous).Anonymous.ulVal = bitrate;
                        let _ = codec_api.SetValue(&CODECAPI_AVENC_COMMON_MEAN_BIT_RATE, &bitrate_val);
                    }
                }
            }
            Self::OpenH264 { encoder, bitrate: current_bitrate, .. } => {
                if *current_bitrate == bitrate {
                    return Ok(());
                }
                *current_bitrate = bitrate;
                unsafe {
                    let raw = encoder.raw_api();
                    let mut bitrate_val: i32 = bitrate as i32;
                    let _ = raw.set_option(8, std::ptr::addr_of_mut!(bitrate_val).cast());
                }
            }
        }
        Ok(())
    }

    // Unsafe Media Foundation helper function which guarantees that no raw windows::core::Error ever escapes
    unsafe fn encode_mf(
        transform: &IMFTransform,
        fps: u32,
        frame_count: &mut u64,
        yuv: &crate::plugins::remotedesktop::shared::yuv::Yuv420Planes,
        force_keyframe: bool,
    ) -> Result<(Vec<u8>, bool), windows::core::Error> {
        unsafe {
        let total_size = if yuv.is_nv12 {
            yuv.nv12_buf.len()
        } else {
            yuv.y().len() + yuv.u().len() + yuv.v().len()
        };

        // Query input stream info to ensure buffer is properly padded/aligned for the encoder
        let mut stream_info = MFT_INPUT_STREAM_INFO::default();
        let _ = transform.GetInputStreamInfo(0, &mut stream_info);

        // Dynamically compute the macroblock-aligned size (16-pixel width/height alignment for H.264 MFT)
        let aligned_width = (yuv.width + 15) & !15;
        let aligned_height = (yuv.height + 15) & !15;
        let aligned_total_size = aligned_width * aligned_height * 3 / 2;

        let mf_calculated_size =
            MFCalculateImageSize(&MFVIDEO_FORMAT_NV12, aligned_width as u32, aligned_height as u32).unwrap_or(0);

        let allocation_size = (aligned_total_size as u32).max(mf_calculated_size).max(stream_info.cbSize);

        tracing::debug!("MF_ENCODER_ALLOC_DEBUG: width={}, height={}, yuv.width={}, yuv.height={}, total_size={}, aligned_total_size={}, mf_calculated_size={}, allocation_size={}, cbSize={}", yuv.width, yuv.height, yuv.width, yuv.height, total_size, aligned_total_size, mf_calculated_size, allocation_size, stream_info.cbSize);

        // 1. Create standard contiguous 1D Media Buffer with generous padding
        let buffer_create_size = allocation_size.max(4 * 1024 * 1024);
        let buffer: IMFMediaBuffer = MFCreateMemoryBuffer(buffer_create_size)?;

        let mut dest_ptr: *mut u8 = std::ptr::null_mut();
        let mut max_len = 0u32;
        let mut cur_len = 0u32;

        buffer.Lock(&mut dest_ptr, Some(&mut max_len), Some(&mut cur_len))?;
        if dest_ptr.is_null() {
            let _ = buffer.Unlock();
            return Err(windows::core::Error::from(windows::core::HRESULT::from_win32(13))); // ERROR_INVALID_DATA
        }

        // Zero-initialize the entire buffer to clear any padding regions
        std::ptr::write_bytes(dest_ptr, 0, allocation_size as usize);

        if yuv.is_nv12 {
            let y_len = yuv.width * yuv.height;
            let uv_len = yuv.width * yuv.height / 2;

            // Copy Y plane to offset 0
            std::ptr::copy_nonoverlapping(yuv.nv12_buf.as_ptr(), dest_ptr, y_len);

            // Copy UV plane to offset (aligned_width * aligned_height)
            let src_uv_ptr = yuv.nv12_buf.as_ptr().add(y_len);
            let dest_uv_ptr = dest_ptr.add(aligned_width * aligned_height  );
            std::ptr::copy_nonoverlapping(src_uv_ptr, dest_uv_ptr, uv_len);
        } else {
            let y_plane = yuv.y();
            let u_plane = yuv.u();
            let v_plane = yuv.v();
            let y_size = y_plane.len();

            // Copy Y plane directly
            std::ptr::copy_nonoverlapping(y_plane.as_ptr(), dest_ptr, y_size);

            // Interleave U and V planes into the NV12 UV plane at offset (aligned_width * aligned_height)
            let uv_dest = dest_ptr.add(aligned_width * aligned_height  );
            for i in 0..u_plane.len() {
                *uv_dest.add(i * 2) = u_plane[i];
                *uv_dest.add(i * 2 + 1) = v_plane[i];
            }
        }
        let _ = buffer.Unlock();
        buffer.SetCurrentLength(allocation_size)?;

        // 2. Create Input Sample and attach buffer
        let sample: IMFSample = MFCreateSample()?;
        sample.AddBuffer(&buffer)?;

        // Set frame timings (in 100-nanosecond units)
        let frame_duration = 10_000_000 / fps as i64;
        let timestamp = *frame_count as i64 * frame_duration;
        sample.SetSampleDuration(frame_duration)?;
        sample.SetSampleTime(timestamp)?;

        // 3. Handle Keyframe Request via ICodecAPI if needed
        if force_keyframe
            && let Ok(codec_api) = transform.cast::<ICodecAPI>() {
                let mut force_val = VARIANT::default();
                (*force_val.Anonymous.Anonymous).vt = VT_UI4;
                (*force_val.Anonymous.Anonymous).Anonymous.ulVal = 1;
                let _ = codec_api.SetValue(&CODECAPI_AVENC_VIDEO_FORCE_KEY_FRAME, &force_val);
            }

        // 4. Feed input to the encoder MFT
        transform.ProcessInput(0, Some(&sample), 0)?;
        *frame_count += 1;

        // 5. Query and pull output buffer from MFT
        let mut out_stream_info = windows::Win32::Media::MediaFoundation::MFT_OUTPUT_STREAM_INFO::default();
        if let Ok(info) = transform.GetOutputStreamInfo(0) {
            out_stream_info = info;
        }
        let out_buffer_size = out_stream_info.cbSize.max(1024 * 1024);

        let out_buffer: IMFMediaBuffer = MFCreateMemoryBuffer(out_buffer_size)?;
        let out_sample: IMFSample = MFCreateSample()?;
        out_sample.AddBuffer(&out_buffer)?;

        let mut output_buffers = [MFT_OUTPUT_DATA_BUFFER {
            dwStreamID: 0,
            pSample: std::mem::ManuallyDrop::new(Some(out_sample)),
            dwStatus: 0,
            pEvents: std::mem::ManuallyDrop::new(None),
        }];

        let mut status = 0u32;
        let res = transform.ProcessOutput(0, &mut output_buffers, &mut status);

        let [output_data_buffer] = output_buffers;

        match res {
            Ok(()) => {
                let mut out_bytes = Vec::new();
                let mut is_keyframe = false;

                if let Some(sample) = &*output_data_buffer.pSample {
                    // Extract contiguous encoded bytes
                    if let Ok(flat_buffer) = sample.ConvertToContiguousBuffer() {
                        let mut raw_ptr: *mut u8 = std::ptr::null_mut();
                        let mut max_l = 0u32;
                        let mut cur_l = 0u32;

                        if flat_buffer.Lock(&mut raw_ptr, Some(&mut max_l), Some(&mut cur_l)).is_ok() {
                            if !raw_ptr.is_null() && cur_l > 0 {
                                out_bytes.resize(cur_l as usize, 0);
                                std::ptr::copy_nonoverlapping(raw_ptr, out_bytes.as_mut_ptr(), cur_l as usize);
                            }
                            let _ = flat_buffer.Unlock();
                        }
                    }

                    // Determine if output frame is a keyframe (clean point)
                    if let Ok(clean_point) = sample.GetUINT32(&MFSAMPLE_EXTENSION_CLEAN_POINT) {
                        is_keyframe = clean_point == 1;
                    }
                }

                // Release COM references
                let _sample = std::mem::ManuallyDrop::into_inner(output_data_buffer.pSample);
                let _events = std::mem::ManuallyDrop::into_inner(output_data_buffer.pEvents);

                Ok((out_bytes, is_keyframe))
            }
            Err(e) if e.code().0 as u32 == 0xC00D6D61 => {
                // Release COM references
                let _sample = std::mem::ManuallyDrop::into_inner(output_data_buffer.pSample);
                let _events = std::mem::ManuallyDrop::into_inner(output_data_buffer.pEvents);

                // MF_E_TRANSFORM_NEED_MORE_INPUT (0xC00D6D61) is expected during initial buffering
                Ok((Vec::new(), false))
            }
            Err(e) => {
                // Release COM references
                let _sample = std::mem::ManuallyDrop::into_inner(output_data_buffer.pSample);
                let _events = std::mem::ManuallyDrop::into_inner(output_data_buffer.pEvents);

                Err(e)
            }
        }
        }
    }

    pub fn encode(&mut self, yuv: &crate::plugins::remotedesktop::shared::yuv::Yuv420Planes, force_keyframe: bool) -> Result<(Vec<u8>, bool)> {
        match self {
            Self::MediaFoundation {
                transform,
                fps,
                frame_count,
                ..
            } => {
                unsafe {
                    Self::encode_mf(transform, *fps, frame_count, yuv, force_keyframe)
                        .map_err(|e| anyhow::anyhow!("Media Foundation encode failed: HRESULT 0x{:08X}", e.code().0))
                }
            }
            Self::OpenH264 { encoder, frame_count, .. } => {
                if force_keyframe {
                    encoder.force_intra_frame();
                }
                let bitstream = encoder.encode(yuv)?;
                let actual_frame_type = bitstream.frame_type();
                let actual_is_keyframe = actual_frame_type == openh264::encoder::FrameType::IDR
                    || actual_frame_type == openh264::encoder::FrameType::I;
                let mut temp_buf = Vec::new();
                bitstream.write_vec(&mut temp_buf);
                *frame_count += 1;
                Ok((temp_buf, actual_is_keyframe))
            }
        }
    }
}
