use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};
use openh264::formats::YUVSource;
use windows::core::{ComInterface, GUID};
use windows::Win32::Media::MediaFoundation::{
    MFStartup, MFCreateMediaType, MFCreateSample, MFCreateMemoryBuffer,
    IMFTransform, IMFMediaType, IMFSample, IMFMediaBuffer,
    MFTEnumEx, IMFActivate, MFT_OUTPUT_DATA_BUFFER, MFT_REGISTER_TYPE_INFO,
    MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER,
    MFT_ENUM_FLAG_SYNCMFT, MFT_ENUM_FLAG_ASYNCMFT, MFT_ENUM_FLAG_LOCALMFT,
    ICodecAPI, MFT_ENUM_FLAG,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CLSCTX_INPROC_SERVER, CoTaskMemFree,
};
use windows::Win32::System::Variant::{VARIANT, VT_UI4};

// ─── Manual GUID Constants for Maximum Compatibility ───
pub const CLSID_CMSH264_ENCODER_MFT: GUID = GUID::from_u128(0x6cadeb8d_61b3_4d3d_9262_601e35326c92);

pub const MF_MT_MAJOR_TYPE: GUID = GUID::from_u128(0x48eba18e_f8c9_4687_bf11_0a74c9f96a8f);
pub const MF_MT_SUBTYPE: GUID = GUID::from_u128(0xf7e34c10_a2c3_4d3d_9262_601e35326c92);
pub const MF_MT_FRAME_SIZE: GUID = GUID::from_u128(0x1652c33d_ac29_4a5c_88d9_2c12c3d5ef5f);
pub const MF_MT_FRAME_RATE: GUID = GUID::from_u128(0xc459b2e5_9a85_41a4_be3b_7c1340f16692);
pub const MF_MT_PIXEL_ASPECT_RATIO: GUID = GUID::from_u128(0xc637a4e5_a2c3_4d3d_9262_601e35326c92);
pub const MF_MT_INTERLACE_MODE: GUID = GUID::from_u128(0xe27530c8_43c3_4d57_a0d4_dc4f3a384b06);
pub const MF_MT_AVG_BITRATE: GUID = GUID::from_u128(0x5690b2b8_a6b0_4fd6_ba1e_601e35326c92);
pub const MF_MT_MPEG2_PROFILE: GUID = GUID::from_u128(0xad76a80b_2d5c_4e0b_b355_68e659158270);

pub const MFMEDIA_TYPE_VIDEO: GUID = GUID::from_u128(0x73646976_0000_0010_8000_00aa00389b71);
pub const MFVIDEO_FORMAT_H264: GUID = GUID::from_u128(0x34363248_0000_0010_8000_00aa00389b71);
pub const MFVIDEO_FORMAT_IYUV: GUID = GUID::from_u128(0x56555949_0000_0010_8000_00aa00389b71);
pub const MFVIDEO_FORMAT_NV12: GUID = GUID::from_u128(0x3231564e_0000_0010_8000_00aa00389b71);

pub const CODECAPI_AVENC_COMMON_RATE_CONTROL_MODE: GUID = GUID::from_u128(0x1c0608e1_d4c7_41e3_8e5a_7c4e15326c92);
pub const CODECAPI_AVENC_COMMON_MEAN_BIT_RATE: GUID = GUID::from_u128(0x5690b2b8_a6b0_4fd6_ba1e_601e35326c92);
pub const CODECAPI_AVENC_VIDEO_FORCE_KEY_FRAME: GUID = GUID::from_u128(0x398c39b7_be56_4228_af50_b4cb15326c92);
pub const CODECAPI_AVLOW_LATENCY_MODE: GUID = GUID::from_u128(0x9c27891a_ed7a_40e1_88e8_b22727a024ee);

pub const MFSAMPLE_EXTENSION_CLEAN_POINT: GUID = GUID::from_u128(0x9cdf01d8_a0f0_43ba_b077_eaa06cbd728a);
pub const MF_TRANSFORM_ASYNC_UNLOCK: GUID = GUID::from_u128(0xe5666d6b_3422_4eb6_a421_da7db1f8e207);

// Guard to ensure MFStartup / MFShutdown are called once and matched correctly
static MF_INITIALIZED: AtomicBool = AtomicBool::new(false);

fn startup_media_foundation() -> Result<(), windows::core::Error> {
    if !MF_INITIALIZED.load(Ordering::Acquire) {
        unsafe {
            // MF_VERSION = 0x00020070 (standard Windows 10/11 version)
            MFStartup(0x00020070, 0)?;
        }
        MF_INITIALIZED.store(true, Ordering::Release);
        tracing::info!("Media Foundation initialized successfully");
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
        encoder: openh264::encoder::Encoder,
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
            // Unlock asynchronous processing for hardware MFTs to bypass MF_E_TRANSFORM_ASYNC_LOCKED (0xC00D6D77)
            if let Ok(attributes) = transform.GetAttributes() {
                let _ = attributes.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
            }

            // Query ICodecAPI and set settings
            if let Ok(codec_api) = transform.cast::<ICodecAPI>() {
                // Enable Low Latency mode
                let mut low_latency = VARIANT::default();
                (*low_latency.Anonymous.Anonymous).vt = VT_UI4;
                (*low_latency.Anonymous.Anonymous).Anonymous.ulVal = 1;
                let _ = codec_api.SetValue(&CODECAPI_AVLOW_LATENCY_MODE, &low_latency);

                // Set Rate Control Mode to CBR (0)
                let mut rc_mode = VARIANT::default();
                (*rc_mode.Anonymous.Anonymous).vt = VT_UI4;
                (*rc_mode.Anonymous.Anonymous).Anonymous.ulVal = 0;
                let _ = codec_api.SetValue(&CODECAPI_AVENC_COMMON_RATE_CONTROL_MODE, &rc_mode);

                // Set initial bitrate
                let mut bitrate_val = VARIANT::default();
                (*bitrate_val.Anonymous.Anonymous).vt = VT_UI4;
                (*bitrate_val.Anonymous.Anonymous).Anonymous.ulVal = bitrate;
                let _ = codec_api.SetValue(&CODECAPI_AVENC_COMMON_MEAN_BIT_RATE, &bitrate_val);
            }

            // Negotiate media types
            let mut selected_output: Option<IMFMediaType> = None;
            let mut type_index = 0;
            while let Ok(available_type) = transform.GetOutputAvailableType(0, type_index) {
                if let Ok(major) = available_type.GetGUID(&MF_MT_MAJOR_TYPE) {
                    if let Ok(sub) = available_type.GetGUID(&MF_MT_SUBTYPE) {
                        if major == MFMEDIA_TYPE_VIDEO && sub == MFVIDEO_FORMAT_H264 {
                            selected_output = Some(available_type);
                            break;
                        }
                    }
                }
                type_index += 1;
            }

            let output_type = match selected_output {
                Some(t) => t,
                None => {
                    let t: IMFMediaType = MFCreateMediaType()?;
                    t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMEDIA_TYPE_VIDEO)?;
                    t.SetGUID(&MF_MT_SUBTYPE, &MFVIDEO_FORMAT_H264)?;
                    t
                }
            };

            output_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMEDIA_TYPE_VIDEO)?;
            output_type.SetGUID(&MF_MT_SUBTYPE, &MFVIDEO_FORMAT_H264)?;
            output_type.SetUINT64(&MF_MT_FRAME_SIZE, ((width as u64) << 32) | (height as u64))?;
            output_type.SetUINT64(&MF_MT_FRAME_RATE, ((fps as u64) << 32) | 1)?;
            output_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)?;
            output_type.SetUINT32(&MF_MT_INTERLACE_MODE, 2)?; // 2 = MFVideoInterlace_Progressive
            output_type.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
            
            // Set H.264 Profile explicitly (77 = Main Profile) as many hardware MFTs reject negotiation without it.
            output_type.SetUINT32(&MF_MT_MPEG2_PROFILE, 77)?;

            let input_type: IMFMediaType = MFCreateMediaType()?;
            input_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMEDIA_TYPE_VIDEO)?;
            input_type.SetGUID(&MF_MT_SUBTYPE, &MFVIDEO_FORMAT_NV12)?;
            input_type.SetUINT64(&MF_MT_FRAME_SIZE, ((width as u64) << 32) | (height as u64))?;
            input_type.SetUINT64(&MF_MT_FRAME_RATE, ((fps as u64) << 32) | 1)?;
            input_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)?;
            input_type.SetUINT32(&MF_MT_INTERLACE_MODE, 2)?;

            // Negotiate media types in the standard recommended order (OutputType first, then InputType)
            transform.SetOutputType(0, &output_type, 0)?;
            transform.SetInputType(0, &input_type, 0)?;
        }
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

            // Broader flags: synchronous, asynchronous, hardware, local, sorted.
            let flags = MFT_ENUM_FLAG_SYNCMFT.0 
                      | MFT_ENUM_FLAG_ASYNCMFT.0 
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
            tracing::info!("Attempting to configure H.264 MFT from system enumeration...");
            match Self::setup_transform(&mft_t, width, height, fps, bitrate) {
                Ok(()) => {
                    tracing::info!("Successfully configured H.264 MFT!");
                    transform = Some(mft_t);
                    break;
                }
                Err(e) => {
                    // Sanitized error logging to prevent invoking the buggy windows::core::Error::message()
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
                                tracing::info!("Successfully configured Microsoft H.264 software MFT fallback.");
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
            
            tracing::info!("Successfully initialized software OpenH264 CPU encoder fallback.");
            Ok(Self::OpenH264 {
                encoder,
                width,
                height,
                fps,
                bitrate,
                frame_count: 0,
            })
        }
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
        yuv: &crate::plugins::remotedesktop::Yuv420Planes,
        force_keyframe: bool,
    ) -> Result<(Vec<u8>, bool), windows::core::Error> {
        unsafe {
        let y_plane = yuv.y();
        let u_plane = yuv.u();
        let v_plane = yuv.v();

        let y_size = y_plane.len();
        let uv_size = u_plane.len() + v_plane.len();
        let total_size = y_size + uv_size;

        // 1. Create Media Buffer and copy data converting planar YUV420p to NV12 format
        let buffer: IMFMediaBuffer = MFCreateMemoryBuffer(total_size as u32)?;
        let mut dest_ptr: *mut u8 = std::ptr::null_mut();
        let mut max_len = 0u32;
        let mut cur_len = 0u32;

        buffer.Lock(&mut dest_ptr, Some(&mut max_len), Some(&mut cur_len))?;
        if dest_ptr.is_null() {
            let _ = buffer.Unlock();
            return Err(windows::core::Error::from(windows::core::HRESULT::from_win32(13))); // ERROR_INVALID_DATA
        }

        // Copy Y plane directly
        std::ptr::copy_nonoverlapping(y_plane.as_ptr(), dest_ptr, y_size);

        // Interleave U and V planes into the NV12 UV plane
        let uv_dest = dest_ptr.add(y_size);
        for i in 0..u_plane.len() {
            *uv_dest.add(i * 2) = u_plane[i];
            *uv_dest.add(i * 2 + 1) = v_plane[i];
        }

        buffer.Unlock()?;
        buffer.SetCurrentLength(total_size as u32)?;

        // 2. Create Input Sample and attach buffer
        let sample: IMFSample = MFCreateSample()?;
        sample.AddBuffer(&buffer)?;

        // Set frame timings (in 100-nanosecond units)
        let frame_duration = 10_000_000 / fps as i64;
        let timestamp = *frame_count as i64 * frame_duration;
        sample.SetSampleDuration(frame_duration)?;
        sample.SetSampleTime(timestamp)?;

        // 3. Handle Keyframe Request via ICodecAPI if needed
        if force_keyframe {
            if let Ok(codec_api) = transform.cast::<ICodecAPI>() {
                let mut force_val = VARIANT::default();
                (*force_val.Anonymous.Anonymous).vt = VT_UI4;
                (*force_val.Anonymous.Anonymous).Anonymous.ulVal = 1;
                let _ = codec_api.SetValue(&CODECAPI_AVENC_VIDEO_FORCE_KEY_FRAME, &force_val);
            }
        }

        // 4. Feed input to the encoder MFT
        transform.ProcessInput(0, Some(&sample), 0)?;
        *frame_count += 1;

        // 5. Query and pull output buffer from MFT
        let output_buffer_size = 1024 * 1024;
        let out_buffer: IMFMediaBuffer = MFCreateMemoryBuffer(output_buffer_size)?;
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

    pub fn encode(&mut self, yuv: &crate::plugins::remotedesktop::Yuv420Planes, force_keyframe: bool) -> Result<(Vec<u8>, bool)> {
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
