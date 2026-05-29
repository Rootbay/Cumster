//! DXGI Desktop Duplication API capture — GPU-accelerated screen capture.
//! Falls back gracefully if DXGI is unavailable (e.g. RDP sessions, pre-Win8).

#![allow(dead_code)]

use anyhow::Result;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET,
    D3D11_CPU_ACCESS_READ,
    D3D11_CREATE_DEVICE_FLAG,
    D3D11_MAP_READ,
    D3D11_MAPPED_SUBRESOURCE,
    D3D11_SDK_VERSION,
    D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT,
    D3D11_USAGE_STAGING,
    D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
    D3D11_VIDEO_PROCESSOR_CONTENT_DESC,
    D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_STREAM,
    D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
    D3D11_VPIV_DIMENSION_TEXTURE2D,
    D3D11_VPOV_DIMENSION_TEXTURE2D,
    D3D11CreateDevice,
    ID3D11Device,
    ID3D11DeviceContext,
    ID3D11Texture2D,
    ID3D11VideoContext,
    ID3D11VideoDevice,
    ID3D11VideoProcessor,
    ID3D11VideoProcessorInputView,
    ID3D11VideoProcessorOutputView,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_INVALID_CALL,
    DXGI_ERROR_SESSION_DISCONNECTED, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_DESC,
    DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTDUPL_POINTER_SHAPE_INFO, DXGI_OUTPUT_DESC, IDXGIAdapter1,
    IDXGIFactory1, IDXGIOutput, IDXGIOutput1, IDXGIOutputDuplication,
};
use windows::core::ComInterface;

pub trait SafeWinError {
    fn safe_err(self) -> anyhow::Error;
}

impl SafeWinError for windows::core::Error {
    fn safe_err(self) -> anyhow::Error {
        anyhow::anyhow!("HRESULT 0x{:08X}", self.code().0)
    }
}

pub trait SafeWinResult<T> {
    fn safe_err(self) -> Result<T, anyhow::Error>;
}

impl<T> SafeWinResult<T> for Result<T, windows::core::Error> {
    fn safe_err(self) -> Result<T, anyhow::Error> {
        self.map_err(|e| e.safe_err())
    }
}

pub struct DxgiCapture {
    pub left: i32,
    pub top: i32,
    _device: ID3D11Device,
    context: ID3D11DeviceContext,
    video_context: ID3D11VideoContext,
    video_processor: ID3D11VideoProcessor,
    duplication: IDXGIOutputDuplication,
    staging: ID3D11Texture2D,
    decoder_tex: ID3D11Texture2D,
    vp_input_view: ID3D11VideoProcessorInputView,
    render_tex: ID3D11Texture2D,
    vp_output_view: ID3D11VideoProcessorOutputView,
    width: u32,
    height: u32,
    physical_width: u32,
    physical_height: u32,
    monitor_index: u8,
    pointer_shape: Vec<u8>,
    pointer_info: DXGI_OUTDUPL_POINTER_SHAPE_INFO,
    pointer_pos: (i32, i32),
    pointer_visible: bool,
    cursor_bg: Vec<u8>,
    last_cursor_rect: (i32, i32, u32, u32),
    first_frame: bool,
    target_width: u32,
    target_height: u32,
}

impl DxgiCapture {
    /// Try to initialize DXGI Desktop Duplication. Returns Err if unsupported.
    pub fn try_new(monitor_index: u8, target_width: u32, target_height: u32) -> Result<Self> {
        let (
            device,
            context,
            video_context,
            video_processor,
            duplication,
            staging,
            decoder_tex,
            vp_input_view,
            render_tex,
            vp_output_view,
            width,
            height,
            physical_width,
            physical_height,
            left,
            top,
        ) = Self::init_dxgi(monitor_index, target_width, target_height)?;

        tracing::info!(
            "DXGI Desktop Duplication + GPU VP initialized: {}x{}",
            width,
            height
        );

        Ok(Self {
            left,
            top,
            _device: device,
            context,
            video_context,
            video_processor,
            duplication,
            staging,
            decoder_tex,
            vp_input_view,
            render_tex,
            vp_output_view,
            width,
            height,
            physical_width,
            physical_height,
            monitor_index,
            pointer_shape: Vec::new(),
            pointer_info: DXGI_OUTDUPL_POINTER_SHAPE_INFO::default(),
            pointer_pos: (0, 0),
            pointer_visible: false,
            cursor_bg: Vec::new(),
            last_cursor_rect: (0, 0, 0, 0),
            first_frame: true,
            target_width,
            target_height,
        })
    }

    fn init_dxgi(
        monitor_index: u8,
        target_width: u32,
        target_height: u32,
    ) -> Result<(
        ID3D11Device,
        ID3D11DeviceContext,
        ID3D11VideoContext,
        ID3D11VideoProcessor,
        IDXGIOutputDuplication,
        ID3D11Texture2D,
        ID3D11Texture2D,
        ID3D11VideoProcessorInputView,
        ID3D11Texture2D,
        ID3D11VideoProcessorOutputView,
        u32,
        u32,
        u32,
        u32,
        i32,
        i32,
    )> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1().safe_err()?;
            let mut target_adapter: Option<IDXGIAdapter1> = None;
            let mut target_output: Option<IDXGIOutput> = None;

            let mut current_idx = 0;
            let mut adapter_idx = 0;
            'find: while let Ok(adapter) = factory.EnumAdapters1(adapter_idx) {
                let mut output_idx = 0;
                while let Ok(output) = adapter.EnumOutputs(output_idx) {
                    if current_idx == monitor_index {
                        target_adapter = Some(adapter.clone());
                        target_output = Some(output);
                        break 'find;
                    }
                    current_idx += 1;
                    output_idx += 1;
                }
                adapter_idx += 1;
            }

            let adapter =
                target_adapter.ok_or_else(|| anyhow::anyhow!("Monitor index out of bounds"))?;
            let output = target_output.ok_or_else(|| anyhow::anyhow!("Target output not found"))?;

            let mut device = None;
            let mut context = None;

            D3D11CreateDevice(
                &adapter,
                windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN,
                None,
                D3D11_CREATE_DEVICE_FLAG(0),
                None,
                D3D11_SDK_VERSION,
                Some(&raw mut device),
                None,
                Some(&raw mut context),
            ).safe_err()?;
            let device =
                device.ok_or_else(|| anyhow::anyhow!("D3D11 device creation returned null"))?;
            let context =
                context.ok_or_else(|| anyhow::anyhow!("D3D11 context creation returned null"))?;

            let output1: IDXGIOutput1 = output.cast().safe_err()?;
            let duplication = output1.DuplicateOutput(&device).safe_err()?;

            let mut desc = DXGI_OUTDUPL_DESC::default();
            duplication.GetDesc(&raw mut desc);
            let physical_width = desc.ModeDesc.Width;
            let physical_height = desc.ModeDesc.Height;

            let mut desc_out = DXGI_OUTPUT_DESC::default();
            let _ = output.GetDesc(&raw mut desc_out);
            let left = desc_out.DesktopCoordinates.left;
            let top = desc_out.DesktopCoordinates.top;

            let resolved_width = if target_width == 0 { physical_width } else { target_width } & !1;
            let resolved_height = if target_height == 0 { physical_height } else { target_height } & !1;

            let tex_desc_bgra_decoder = D3D11_TEXTURE2D_DESC {
                Width: physical_width,
                Height: physical_height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut decoder_tex: Option<ID3D11Texture2D> = None;
            device.CreateTexture2D(
                &raw const tex_desc_bgra_decoder,
                None,
                Some(&raw mut decoder_tex),
            ).safe_err()?;
            let decoder_tex = decoder_tex.ok_or_else(|| anyhow::anyhow!("Failed to create decoder_tex"))?;

            let tex_desc_nv12_render = D3D11_TEXTURE2D_DESC {
                Width: resolved_width,
                Height: resolved_height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_NV12,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut render_tex: Option<ID3D11Texture2D> = None;
            device.CreateTexture2D(
                &raw const tex_desc_nv12_render,
                None,
                Some(&raw mut render_tex),
            ).safe_err()?;
            let render_tex = render_tex.ok_or_else(|| anyhow::anyhow!("Failed to create render_tex"))?;

            let tex_desc_nv12_staging = D3D11_TEXTURE2D_DESC {
                Width: resolved_width,
                Height: resolved_height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_NV12,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut staging: Option<ID3D11Texture2D> = None;
            device.CreateTexture2D(
                &raw const tex_desc_nv12_staging,
                None,
                Some(&raw mut staging),
            ).safe_err()?;
            let staging =
                staging.ok_or_else(|| anyhow::anyhow!("CreateTexture2D returned null"))?;

            // Video Processor Initialization
            let video_device: ID3D11VideoDevice = device.cast().safe_err()?;
            let video_context: ID3D11VideoContext = context.cast().safe_err()?;

            let vp_desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: windows::Win32::Graphics::Dxgi::Common::DXGI_RATIONAL {
                    Numerator: 60,
                    Denominator: 1,
                },
                InputWidth: physical_width,
                InputHeight: physical_height,
                OutputFrameRate: windows::Win32::Graphics::Dxgi::Common::DXGI_RATIONAL {
                    Numerator: 60,
                    Denominator: 1,
                },
                OutputWidth: resolved_width,
                OutputHeight: resolved_height,
                Usage: D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
            };

            let vp_enum = video_device.CreateVideoProcessorEnumerator(&vp_desc).safe_err()?;

            let video_processor = video_device.CreateVideoProcessor(&vp_enum, 0).safe_err()?;

            let mut input_view_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC::default();
            input_view_desc.FourCC = 0;
            input_view_desc.ViewDimension = D3D11_VPIV_DIMENSION_TEXTURE2D;
            input_view_desc.Anonymous.Texture2D.MipSlice = 0;
            input_view_desc.Anonymous.Texture2D.ArraySlice = 0;

            let mut vp_input_view: Option<ID3D11VideoProcessorInputView> = None;
            video_device.CreateVideoProcessorInputView(
                &decoder_tex,
                &vp_enum,
                &raw const input_view_desc,
                Some(&raw mut vp_input_view),
            ).safe_err()?;
            let vp_input_view = vp_input_view.ok_or_else(|| anyhow::anyhow!("Failed to create vp_input_view"))?;

            let mut output_view_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC::default();
            output_view_desc.ViewDimension = D3D11_VPOV_DIMENSION_TEXTURE2D;
            output_view_desc.Anonymous.Texture2D.MipSlice = 0;

            let mut vp_output_view: Option<ID3D11VideoProcessorOutputView> = None;
            video_device.CreateVideoProcessorOutputView(
                &render_tex,
                &vp_enum,
                &raw const output_view_desc,
                Some(&raw mut vp_output_view),
            ).safe_err()?;
            let vp_output_view = vp_output_view.ok_or_else(|| anyhow::anyhow!("Failed to create vp_output_view"))?;

            Ok((
                device,
                context,
                video_context,
                video_processor,
                duplication,
                staging,
                decoder_tex,
                vp_input_view,
                render_tex,
                vp_output_view,
                resolved_width,
                resolved_height,
                physical_width,
                physical_height,
                left,
                top,
            ))
        }
    }

    pub fn reinit(&mut self) -> Result<()> {
        tracing::warn!("Reinitializing DXGI capture due to device loss...");
        
        // 1. Clear state on old context to unbind views/textures from D3D11 pipeline
        unsafe {
            self.context.ClearState();
        }

        // 2. Initialize new Direct3D11 device, context and resources
        let (
            device,
            context,
            video_context,
            video_processor,
            duplication,
            staging,
            decoder_tex,
            vp_input_view,
            render_tex,
            vp_output_view,
            width,
            height,
            physical_width,
            physical_height,
            left,
            top,
        ) = Self::init_dxgi(self.monitor_index, self.target_width, self.target_height)?;
        
        // 3. Assign new COM resources, dropping old ones in exact dependency order:
        //    (Views -> Textures -> Processors/Output -> Contexts -> Device)
        self.left = left;
        self.top = top;
        self.vp_input_view = vp_input_view;
        self.vp_output_view = vp_output_view;
        self.decoder_tex = decoder_tex;
        self.render_tex = render_tex;
        self.staging = staging;
        self.video_processor = video_processor;
        self.duplication = duplication;
        self.video_context = video_context;
        self.context = context;
        self._device = device;

        self.width = width;
        self.height = height;
        self.physical_width = physical_width;
        self.physical_height = physical_height;
        self.pointer_shape.clear();
        self.first_frame = true;
        Ok(())
    }

    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }
    #[must_use]
    pub fn physical_width(&self) -> u32 {
        self.physical_width
    }
    #[must_use]
    pub fn physical_height(&self) -> u32 {
        self.physical_height
    }

    pub fn capture_frame(
        &mut self,
        yuv_planes: &mut crate::plugins::remotedesktop::Yuv420Planes,
        timeout_ms: u32,
        prefers_nv12: bool,
    ) -> Result<bool> {
        unsafe {
            let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource = None;
            let result = self.duplication.AcquireNextFrame(
                timeout_ms,
                &raw mut frame_info,
                &raw mut resource,
            );

            match result {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(false),
                Err(e)
                    if e.code() == DXGI_ERROR_ACCESS_LOST
                        || e.code() == DXGI_ERROR_SESSION_DISCONNECTED
                        || e.code() == DXGI_ERROR_INVALID_CALL =>
                {
                    self.reinit()?;
                    return Ok(false);
                }
                Err(e) => return Err(e.safe_err()),
            }

            let mut cursor_moved = false;
            if frame_info.LastMouseUpdateTime > 0 {
                cursor_moved = true;
                self.pointer_pos = (
                    frame_info.PointerPosition.Position.x,
                    frame_info.PointerPosition.Position.y,
                );
                self.pointer_visible = frame_info.PointerPosition.Visible.as_bool();

                if frame_info.PointerShapeBufferSize > 0 {
                    let required_size = frame_info.PointerShapeBufferSize as usize;
                    if self.pointer_shape.len() < required_size {
                        self.pointer_shape.resize(required_size, 0);
                    }
                    let mut dummy = 0;
                    let _ = self.duplication.GetFramePointerShape(
                        frame_info.PointerShapeBufferSize,
                        self.pointer_shape.as_mut_ptr().cast(),
                        &raw mut dummy,
                        &raw mut self.pointer_info,
                    );
                }
            }

            let mut is_first = false;
            if self.first_frame {
                self.first_frame = false;
                is_first = true;
            }

            if frame_info.LastPresentTime == 0 && !cursor_moved && !is_first {
                self.duplication.ReleaseFrame().safe_err()?;
                return Ok(false);
            }

            let resource = resource
                .ok_or_else(|| anyhow::anyhow!("AcquireNextFrame returned null resource"))?;
            let texture: ID3D11Texture2D = resource.cast().safe_err()?;

            let mut copied_desktop = false;
            if frame_info.LastPresentTime > 0 || is_first || cursor_moved {
                self.last_cursor_rect = (0, 0, 0, 0); // Disable cursor drawing to bgra_buffer for now

                // 1. Copy Desktop Texture -> Decoder Texture
                self.context.CopyResource(&self.decoder_tex, &texture);

                // 2. Video Processor: Decoder Texture (BGRA) -> NV12 Render Texture
                let stream = D3D11_VIDEO_PROCESSOR_STREAM {
                    Enable: true.into(),
                    OutputIndex: 0,
                    InputFrameOrField: 0,
                    PastFrames: 0,
                    FutureFrames: 0,
                    ppPastSurfaces: std::ptr::null_mut(),
                    ppFutureSurfaces: std::ptr::null_mut(),
                    pInputSurface: std::mem::ManuallyDrop::new(Some(self.vp_input_view.clone())),
                    ppPastSurfacesRight: std::ptr::null_mut(),
                    ppFutureSurfacesRight: std::ptr::null_mut(),
                    pInputSurfaceRight: std::mem::ManuallyDrop::new(None),
                };

                let _ = self.video_context.VideoProcessorBlt(
                    &self.video_processor,
                    &self.vp_output_view,
                    0,
                    &[stream],
                );

                // 3. NV12 Render Texture -> Staging NV12 Texture
                self.context.CopyResource(&self.staging, &self.render_tex);

                // 4. Map and Copy NV12 directly to yuv_planes
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                if self
                    .context
                    .Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&raw mut mapped))
                    .is_ok()
                {
                    let src_pitch = mapped.RowPitch as usize;
                    let src_ptr = mapped.pData as *const u8;

                    let dst_w = self.width as usize;
                    let dst_h = self.height as usize;

                    if prefers_nv12 {
                        yuv_planes.is_nv12 = true;

                        // 1. Copy Y and UV Planes contiguously if pitch matches width
                        if src_pitch == dst_w {
                            let total_nv12_size = dst_w * dst_h * 3 / 2;
                            std::ptr::copy_nonoverlapping(src_ptr, yuv_planes.nv12_buf.as_mut_ptr(), total_nv12_size);
                        } else {
                            // Copy row-by-row sequentially for Y plane
                            for y in 0..dst_h {
                                let src_row_ptr = src_ptr.add(y * src_pitch);
                                let dst_row_ptr = yuv_planes.nv12_buf.as_mut_ptr().add(y * dst_w);
                                std::ptr::copy_nonoverlapping(src_row_ptr, dst_row_ptr, dst_w);
                            }
                            // Copy row-by-row sequentially for UV plane
                            let uv_src_ptr = src_ptr.add(dst_h * src_pitch);
                            let uv_dst_ptr = yuv_planes.nv12_buf.as_mut_ptr().add(dst_w * dst_h);
                            for y in 0..dst_h / 2 {
                                let src_row_ptr = uv_src_ptr.add(y * src_pitch);
                                let dst_row_ptr = uv_dst_ptr.add(y * dst_w);
                                std::ptr::copy_nonoverlapping(src_row_ptr, dst_row_ptr, dst_w);
                            }
                        }
                    } else {
                        yuv_planes.is_nv12 = false;
                        let (y_slice, u_slice, v_slice) = yuv_planes.planes_mut();

                        // 1. Copy Y Plane: if pitch matches width, copy the whole plane in a single call.
                        if src_pitch == dst_w {
                            std::ptr::copy_nonoverlapping(src_ptr, y_slice.as_mut_ptr(), dst_w * dst_h);
                        } else {
                            // Copy row-by-row sequentially to avoid Rayon task scheduling overhead.
                            for y in 0..dst_h {
                                let src_row_ptr = src_ptr.add(y * src_pitch);
                                let dst_row_ptr = y_slice.as_mut_ptr().add(y * dst_w);
                                std::ptr::copy_nonoverlapping(src_row_ptr, dst_row_ptr, dst_w);
                            }
                        }

                        // 2. De-interleave UV Plane: NV12 is U,V,U,V...
                        let uv_src_ptr = src_ptr.add(dst_h * src_pitch);
                        let uv_w = dst_w / 2;
                        let uv_h = dst_h / 2;

                        for y in 0..uv_h {
                            let src_row_ptr = uv_src_ptr.add(y * src_pitch);
                            let u_row_ptr = u_slice.as_mut_ptr().add(y * uv_w);
                            let v_row_ptr = v_slice.as_mut_ptr().add(y * uv_w);
                            
                            let mut x = 0;
                            while x + 3 < uv_w {
                                let uv_quad = std::ptr::read_unaligned(src_row_ptr.add(x * 2).cast::<u64>());
                                
                                let u0 = uv_quad & 0xFF;
                                let u1 = (uv_quad >> 16) & 0xFF;
                                let u2 = (uv_quad >> 32) & 0xFF;
                                let u3 = (uv_quad >> 48) & 0xFF;
                                let u_pack = u0 | (u1 << 8) | (u2 << 16) | (u3 << 24);
                                *u_row_ptr.add(x).cast::<u32>() = u_pack as u32;
                                
                                let v0 = (uv_quad >> 8) & 0xFF;
                                let v1 = (uv_quad >> 24) & 0xFF;
                                let v2 = (uv_quad >> 40) & 0xFF;
                                let v3 = (uv_quad >> 56) & 0xFF;
                                let v_pack = v0 | (v1 << 8) | (v2 << 16) | (v3 << 24);
                                *v_row_ptr.add(x).cast::<u32>() = v_pack as u32;
                                
                                x += 4;
                            }
                            while x < uv_w {
                                *u_row_ptr.add(x) = *src_row_ptr.add(x * 2);
                                *v_row_ptr.add(x) = *src_row_ptr.add(x * 2 + 1);
                                x += 1;
                            }
                        }
                    }

                    // 5. Blend the system cursor directly onto the NV12 or YUV plane in CPU memory!
                    if self.pointer_visible && !self.pointer_shape.is_empty() {
                        let px = self.pointer_pos.0;
                        let py = self.pointer_pos.1;
                        let cx = (px as f32 * (self.width as f32) / (self.physical_width as f32)) as i32;
                        let cy = (py as f32 * (self.height as f32) / (self.physical_height as f32)) as i32;

                        yuv_planes.blend_cursor(
                            cx,
                            cy,
                            &self.pointer_shape,
                            self.pointer_info.Width,
                            self.pointer_info.Height,
                            self.pointer_info.Pitch,
                            self.pointer_info.Type,
                        );
                    }

                    copied_desktop = true;
                    self.context.Unmap(&self.staging, 0);
                }
            }

            self.duplication.ReleaseFrame().safe_err()?;

            Ok(copied_desktop)
        }
    }

    unsafe fn restore_cursor_bg(
        &mut self,
        bgra_buffer: &mut [u8],
        dst_width: u32,
        dst_height: u32,
    ) {
        let (cx, cy, cw, ch) = self.last_cursor_rect;
        if cw == 0 || ch == 0 {
            return;
        }

        let dst_pitch = dst_width as usize * 4;
        let mut bg_idx = 0;
        for y in cy..(cy + ch as i32) {
            if y < 0 || y >= dst_height as i32 {
                bg_idx += (cw * 4) as usize;
                continue;
            }
            let y_usize = y as usize;
            for x in cx..(cx + cw as i32) {
                if x < 0 || x >= dst_width as i32 {
                    bg_idx += 4;
                    continue;
                }
                let x_usize = x as usize;
                let dst_offset = y_usize * dst_pitch + x_usize * 4;
                if dst_offset + 3 < bgra_buffer.len() && bg_idx + 3 < self.cursor_bg.len() {
                    bgra_buffer[dst_offset..dst_offset + 4]
                        .copy_from_slice(&self.cursor_bg[bg_idx..bg_idx + 4]);
                }
                bg_idx += 4;
            }
        }
    }

    unsafe fn draw_cursor(&mut self, bgra_buffer: &mut [u8], dst_width: u32, dst_height: u32) {
        let cx = self.pointer_pos.0;
        let cy = self.pointer_pos.1;
        let cw = self.pointer_info.Width;
        // DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME is 1
        let ch = if self.pointer_info.Type == 1 {
            self.pointer_info.Height / 2
        } else {
            self.pointer_info.Height
        };

        self.last_cursor_rect = (cx, cy, cw, ch);
        let expected_bg_size = (cw * ch * 4) as usize;
        if self.cursor_bg.len() < expected_bg_size {
            self.cursor_bg.resize(expected_bg_size, 0);
        }

        let dst_pitch = dst_width as usize * 4;
        let shape_pitch = self.pointer_info.Pitch as usize;

        let mut bg_idx = 0;
        for y in 0..ch as i32 {
            let screen_y = cy + y;
            for x in 0..cw as i32 {
                let screen_x = cx + x;

                if screen_y >= 0
                    && screen_y < dst_height as i32
                    && screen_x >= 0
                    && screen_x < dst_width as i32
                {
                    let dst_offset = screen_y as usize * dst_pitch + screen_x as usize * 4;
                    if dst_offset + 3 < bgra_buffer.len() && bg_idx + 3 < self.cursor_bg.len() {
                        self.cursor_bg[bg_idx..bg_idx + 4]
                            .copy_from_slice(&bgra_buffer[dst_offset..dst_offset + 4]);
                    }
                }
                bg_idx += 4;

                if screen_y >= 0
                    && screen_y < dst_height as i32
                    && screen_x >= 0
                    && screen_x < dst_width as i32
                {
                    let dst_offset = screen_y as usize * dst_pitch + screen_x as usize * 4;
                    if dst_offset + 3 >= bgra_buffer.len() {
                        continue;
                    }

                    let src_offset = y as usize * shape_pitch + x as usize * 4;

                    // 2 is COLOR, 4 is MASKED_COLOR
                    if self.pointer_info.Type == 2 {
                        if src_offset + 3 < self.pointer_shape.len() {
                            let a = f32::from(self.pointer_shape[src_offset + 3]) / 255.0;
                            if a > 0.0 {
                                bgra_buffer[dst_offset] =
                                    ((f32::from(self.pointer_shape[src_offset]) * a)
                                        + (f32::from(bgra_buffer[dst_offset]) * (1.0 - a)))
                                        as u8;
                                bgra_buffer[dst_offset + 1] =
                                    ((f32::from(self.pointer_shape[src_offset + 1]) * a)
                                        + (f32::from(bgra_buffer[dst_offset + 1]) * (1.0 - a)))
                                        as u8;
                                bgra_buffer[dst_offset + 2] =
                                    ((f32::from(self.pointer_shape[src_offset + 2]) * a)
                                        + (f32::from(bgra_buffer[dst_offset + 2]) * (1.0 - a)))
                                        as u8;
                            }
                        }
                    } else if self.pointer_info.Type == 4
                        && src_offset + 3 < self.pointer_shape.len()
                    {
                        let a = self.pointer_shape[src_offset + 3];
                        if a != 0 {
                            bgra_buffer[dst_offset..dst_offset + 3]
                                .copy_from_slice(&self.pointer_shape[src_offset..src_offset + 3]);
                        }
                    }
                }
            }
        }
    }
}

pub fn enumerate_monitors() -> Result<Vec<shared::models::remotedesktop::MonitorInfo>> {
    unsafe {
        let mut monitors = Vec::new();

        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            let mut adapter_idx = 0;
            let mut global_idx = 0;

            while let Ok(adapter) = factory.EnumAdapters1(adapter_idx) {
                let mut output_idx = 0;
                while let Ok(output) = adapter.EnumOutputs(output_idx) {
                    let mut desc = DXGI_OUTPUT_DESC::default();
                    if output.GetDesc(&raw mut desc).is_ok() {
                        let name = String::from_utf16_lossy(&desc.DeviceName);
                        let name = name.trim_end_matches('\0').to_string();
                        let width = (desc.DesktopCoordinates.right - desc.DesktopCoordinates.left)
                            .unsigned_abs() as u16;
                        let height = (desc.DesktopCoordinates.bottom - desc.DesktopCoordinates.top)
                            .unsigned_abs() as u16;
                        let is_primary =
                            desc.DesktopCoordinates.left == 0 && desc.DesktopCoordinates.top == 0;

                        monitors.push(shared::models::remotedesktop::MonitorInfo {
                            id: global_idx,
                            name,
                            left: desc.DesktopCoordinates.left,
                            top: desc.DesktopCoordinates.top,
                            width,
                            height,
                            is_primary,
                        });
                    }
                    global_idx += 1;
                    output_idx += 1;
                }
                adapter_idx += 1;
            }
        }

        Ok(monitors)
    }
}
