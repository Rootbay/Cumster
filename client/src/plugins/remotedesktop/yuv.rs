use rayon::prelude::*;

// ─── Direct BGRA → YUV420p Conversion ───
// Converts BGRA framebuffer directly to planar YUV420 in a single pass,
// eliminating the intermediate RGB buffer and halving memory traffic.
pub struct Yuv420Planes {
    y: Vec<u8>,
    u: Vec<u8>,
    v: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub nv12_buf: Vec<u8>,
    pub is_nv12: bool,
}

impl Yuv420Planes {
    #[must_use]
    pub fn new(width: usize, height: usize) -> Self {
        let w = (width + 1) & !1;
        let h = (height + 1) & !1;
        Self {
            y: vec![0u8; w * h],
            u: vec![0u8; (w / 2) * (h / 2)],
            v: vec![0u8; (w / 2) * (h / 2)],
            width: w,
            height: h,
            nv12_buf: vec![0u8; w * h * 3 / 2],
            is_nv12: false,
        }
    }

    pub fn y_mut(&mut self) -> &mut [u8] {
        &mut self.y
    }

    pub fn u_mut(&mut self) -> &mut [u8] {
        &mut self.u
    }

    pub fn v_mut(&mut self) -> &mut [u8] {
        &mut self.v
    }

    pub fn planes_mut(&mut self) -> (&mut [u8], &mut [u8], &mut [u8]) {
        (&mut self.y, &mut self.u, &mut self.v)
    }

    pub fn from_nv12(&mut self, nv12: &[u8]) {
        let w = self.width;
        let h = self.height;
        let y_size = w * h;
        let uv_size = (w / 2) * (h / 2) * 2;

        debug_assert!(nv12.len() >= y_size + uv_size);

        // Copy Y plane directly
        self.y.copy_from_slice(&nv12[..y_size]);

        // De-interleave UV plane (NV12 is U,V,U,V...)
        let uv_plane = &nv12[y_size..y_size + uv_size];
        let u_len = self.u.len();
        let u_slice = &mut self.u[..u_len];
        let v_slice = &mut self.v[..u_len];

        let mut i = 0;
        while i + 3 < u_len {
            unsafe {
                let uv_quad = std::ptr::read_unaligned(uv_plane.as_ptr().add(i * 2).cast::<u64>());
                
                let u0 = uv_quad & 0xFF;
                let u1 = (uv_quad >> 16) & 0xFF;
                let u2 = (uv_quad >> 32) & 0xFF;
                let u3 = (uv_quad >> 48) & 0xFF;
                let u_pack = u0 | (u1 << 8) | (u2 << 16) | (u3 << 24);
                *u_slice.as_mut_ptr().add(i).cast::<u32>() = u_pack as u32;
                
                let v0 = (uv_quad >> 8) & 0xFF;
                let v1 = (uv_quad >> 24) & 0xFF;
                let v2 = (uv_quad >> 40) & 0xFF;
                let v3 = (uv_quad >> 56) & 0xFF;
                let v_pack = v0 | (v1 << 8) | (v2 << 16) | (v3 << 24);
                *v_slice.as_mut_ptr().add(i).cast::<u32>() = v_pack as u32;
            }
            i += 4;
        }
        while i < u_len {
            u_slice[i] = uv_plane[i * 2];
            v_slice[i] = uv_plane[i * 2 + 1];
            i += 1;
        }
    }

    /// Convert BGRA framebuffer to `YUV420p` in a single pass using BT.601 coefficients.
    /// Processes 2x2 pixel blocks in parallel across CPU cores.
    pub fn from_bgra(&mut self, bgra: &[u8]) {
        let w = self.width;
        let h = self.height;

        if w * h <= 640 * 480 {
            self.from_bgra_sequential(bgra);
            return;
        }

        let stride = w * 4;
        let uv_w = w / 2;

        debug_assert!(bgra.len() >= w * h * 4);
        debug_assert!(self.y.len() >= w * h);
        debug_assert!(self.u.len() >= uv_w * (h / 2));
        debug_assert!(self.v.len() >= uv_w * (h / 2));

        let chunk_rows: usize = if h.is_multiple_of(60) {
            60
        } else if h.is_multiple_of(20) {
            20
        } else if h.is_multiple_of(8) {
            8
        } else {
            2
        };

        let y_chunk_size = w * chunk_rows;
        let uv_chunk_size = (w / 2) * (chunk_rows / 2);
        let bgra_chunk_size = stride * chunk_rows;

        self.y
            .par_chunks_exact_mut(y_chunk_size)
            .zip(self.u.par_chunks_exact_mut(uv_chunk_size))
            .zip(self.v.par_chunks_exact_mut(uv_chunk_size))
            .zip(bgra.par_chunks_exact(bgra_chunk_size))
            .for_each(|(((y_chunk, u_chunk), v_chunk), bgra_chunk)| {
                let bgra_ptr = bgra_chunk.as_ptr();
                let y_ptr = y_chunk.as_mut_ptr();
                let u_ptr = u_chunk.as_mut_ptr();
                let v_ptr = v_chunk.as_mut_ptr();

                unsafe {
                    for r in (0..chunk_rows).step_by(2) {
                        let mut p0 = bgra_ptr.add(r * stride);
                        let mut p1 = p0.add(stride);
                        let mut py0 = y_ptr.add(r * w);
                        let mut py1 = py0.add(w);
                        let mut pu = u_ptr.add((r / 2) * uv_w);
                        let mut pv = v_ptr.add((r / 2) * uv_w);

                        for _ in 0..(w / 2) {
                            // Read pixels as 32-bit integers to avoid multiple memory accesses
                            // and help LLVM auto-vectorize this into SIMD instructions.
                            let px00 = p0.cast::<u32>().read_unaligned();
                            let px01 = p0.add(4).cast::<u32>().read_unaligned();
                            let px10 = p1.cast::<u32>().read_unaligned();
                            let px11 = p1.add(4).cast::<u32>().read_unaligned();

                            // Top-left pixel
                            let b00 = px00 & 0xFF;
                            let g00 = (px00 >> 8) & 0xFF;
                            let r00 = (px00 >> 16) & 0xFF;

                            // Top-right pixel
                            let b01 = px01 & 0xFF;
                            let g01 = (px01 >> 8) & 0xFF;
                            let r01 = (px01 >> 16) & 0xFF;

                            // Bottom-left pixel
                            let b10 = px10 & 0xFF;
                            let g10 = (px10 >> 8) & 0xFF;
                            let r10 = (px10 >> 16) & 0xFF;

                            // Bottom-right pixel
                            let b11 = px11 & 0xFF;
                            let g11 = (px11 >> 8) & 0xFF;
                            let r11 = (px11 >> 16) & 0xFF;

                            // Y for each pixel (BT.601)
                            let y00 = ((66 * r00 + 129 * g00 + 25 * b00 + 128) >> 8) + 16;
                            let y01 = ((66 * r01 + 129 * g01 + 25 * b01 + 128) >> 8) + 16;
                            let y10 = ((66 * r10 + 129 * g10 + 25 * b10 + 128) >> 8) + 16;
                            let y11 = ((66 * r11 + 129 * g11 + 25 * b11 + 128) >> 8) + 16;

                            // Output is guaranteed to be within [16, 235], so we can safely cast to u8
                            *py0 = y00 as u8;
                            *py0.add(1) = y01 as u8;
                            *py1 = y10 as u8;
                            *py1.add(1) = y11 as u8;

                            // Average color for the 2x2 block → single U,V sample
                            let avg_r = ((r00 + r01 + r10 + r11) >> 2) as i32;
                            let avg_g = ((g00 + g01 + g10 + g11) >> 2) as i32;
                            let avg_b = ((b00 + b01 + b10 + b11) >> 2) as i32;

                            let u_val = ((-38 * avg_r - 74 * avg_g + 112 * avg_b + 128) >> 8) + 128;
                            let v_val = ((112 * avg_r - 94 * avg_g - 18 * avg_b + 128) >> 8) + 128;

                            // Output is guaranteed to be within [16, 240]
                            *pu = u_val as u8;
                            *pv = v_val as u8;

                            p0 = p0.add(8);
                            p1 = p1.add(8);
                            py0 = py0.add(2);
                            py1 = py1.add(2);
                            pu = pu.add(1);
                            pv = pv.add(1);
                        }
                    }
                }
            });
    }

    pub fn from_bgra_sequential(&mut self, bgra: &[u8]) {
        let w = self.width;
        let h = self.height;
        let stride = w * 4;
        let uv_w = w / 2;

        debug_assert!(bgra.len() >= w * h * 4);
        debug_assert!(self.y.len() >= w * h);
        debug_assert!(self.u.len() >= uv_w * (h / 2));
        debug_assert!(self.v.len() >= uv_w * (h / 2));

        let bgra_ptr = bgra.as_ptr();
        let y_ptr = self.y.as_mut_ptr();
        let u_ptr = self.u.as_mut_ptr();
        let v_ptr = self.v.as_mut_ptr();

        unsafe {
            for r in (0..h).step_by(2) {
                let mut p0 = bgra_ptr.add(r * stride);
                let mut p1 = p0.add(stride);
                let mut py0 = y_ptr.add(r * w);
                let mut py1 = py0.add(w);
                let mut pu = u_ptr.add((r / 2) * uv_w);
                let mut pv = v_ptr.add((r / 2) * uv_w);

                for _ in 0..(w / 2) {
                    let px00 = p0.cast::<u32>().read_unaligned();
                    let px01 = p0.add(4).cast::<u32>().read_unaligned();
                    let px10 = p1.cast::<u32>().read_unaligned();
                    let px11 = p1.add(4).cast::<u32>().read_unaligned();

                    let b00 = px00 & 0xFF;
                    let g00 = (px00 >> 8) & 0xFF;
                    let r00 = (px00 >> 16) & 0xFF;

                    let b01 = px01 & 0xFF;
                    let g01 = (px01 >> 8) & 0xFF;
                    let r01 = (px01 >> 16) & 0xFF;

                    let b10 = px10 & 0xFF;
                    let g10 = (px10 >> 8) & 0xFF;
                    let r10 = (px10 >> 16) & 0xFF;

                    let b11 = px11 & 0xFF;
                    let g11 = (px11 >> 8) & 0xFF;
                    let r11 = (px11 >> 16) & 0xFF;

                    let y00 = ((66 * r00 + 129 * g00 + 25 * b00 + 128) >> 8) + 16;
                    let y01 = ((66 * r01 + 129 * g01 + 25 * b01 + 128) >> 8) + 16;
                    let y10 = ((66 * r10 + 129 * g10 + 25 * b10 + 128) >> 8) + 16;
                    let y11 = ((66 * r11 + 129 * g11 + 25 * b11 + 128) >> 8) + 16;

                    *py0 = y00 as u8;
                    *py0.add(1) = y01 as u8;
                    *py1 = y10 as u8;
                    *py1.add(1) = y11 as u8;

                    let avg_r = ((r00 + r01 + r10 + r11) >> 2) as i32;
                    let avg_g = ((g00 + g01 + g10 + g11) >> 2) as i32;
                    let avg_b = ((b00 + b01 + b10 + b11) >> 2) as i32;

                    let u_val = ((-38 * avg_r - 74 * avg_g + 112 * avg_b + 128) >> 8) + 128;
                    let v_val = ((112 * avg_r - 94 * avg_g - 18 * avg_b + 128) >> 8) + 128;

                    *pu = u_val as u8;
                    *pv = v_val as u8;

                    p0 = p0.add(8);
                    p1 = p1.add(8);
                    py0 = py0.add(2);
                    py1 = py1.add(2);
                    pu = pu.add(1);
                    pv = pv.add(1);
                }
            }
        }
    }

    pub fn blend_cursor(
        &mut self,
        cx: i32,
        cy: i32,
        pointer_shape: &[u8],
        cw: u32,
        ch: u32,
        pitch: u32,
        pointer_type: u32,
    ) {
        if self.is_nv12 {
            self.blend_cursor_nv12_impl(cx, cy, pointer_shape, cw, ch, pitch, pointer_type);
            return;
        }

        let dst_w = self.width;
        let dst_h = self.height;

        let shape_pitch = pitch as usize;

        for y in 0..ch as i32 {
            let screen_y = cy + y;
            if screen_y < 0 || screen_y >= dst_h as i32 {
                continue;
            }
            let screen_y_usize = screen_y as usize;

            for x in 0..cw as i32 {
                let screen_x = cx + x;
                if screen_x < 0 || screen_x >= dst_w as i32 {
                    continue;
                }
                let screen_x_usize = screen_x as usize;

                let (r, g, b, a) = if pointer_type == 2 {
                    // Type 2: Color (BGRA)
                    let src_offset = y as usize * shape_pitch + x as usize * 4;
                    if src_offset + 3 >= pointer_shape.len() {
                        continue;
                    }
                    let b = pointer_shape[src_offset];
                    let g = pointer_shape[src_offset + 1];
                    let r = pointer_shape[src_offset + 2];
                    let a = pointer_shape[src_offset + 3];
                    (r, g, b, a)
                } else if pointer_type == 4 {
                    // Type 4: Masked Color
                    let src_offset = y as usize * shape_pitch + x as usize * 4;
                    if src_offset + 3 >= pointer_shape.len() {
                        continue;
                    }
                    let mask_alpha = pointer_shape[src_offset + 3];
                    if mask_alpha != 0 {
                        let b = pointer_shape[src_offset];
                        let g = pointer_shape[src_offset + 1];
                        let r = pointer_shape[src_offset + 2];
                        (r, g, b, 255)
                    } else {
                        continue;
                    }
                } else if pointer_type == 1 {
                    // Type 1: Monochrome cursor
                    // The pointer_shape contains a 1-bpp AND mask followed by a 1-bpp XOR mask.
                    // Each row is padded to DWORD boundaries (4 bytes), which is reflected in `pitch` (shape_pitch).
                    let and_y_offset = y as usize * shape_pitch;
                    let xor_y_offset = (y as usize + ch as usize) * shape_pitch;
                    let byte_x = x as usize / 8;
                    let bit_x = 7 - (x % 8);

                    if xor_y_offset + byte_x >= pointer_shape.len() {
                        continue;
                    }

                    let and_bit = (pointer_shape[and_y_offset + byte_x] >> bit_x) & 1;
                    let xor_bit = (pointer_shape[xor_y_offset + byte_x] >> bit_x) & 1;

                    match (and_bit, xor_bit) {
                        (0, 0) => (0, 0, 0, 255),       // Black
                        (0, 1) => (255, 255, 255, 255), // White
                        (1, 0) => continue,             // Transparent (skip blending)
                        (1, 1) => {
                            // Inverted: Invert the Y plane
                            let y_idx = screen_y_usize * dst_w + screen_x_usize;
                            self.y[y_idx] = 255 - self.y[y_idx];
                            continue;
                        }
                        _ => unreachable!(),
                    }
                } else {
                    continue;
                };

                if a == 0 {
                    continue;
                }

                // Blend factor (0..255)
                let alpha = u32::from(a);
                let inv_alpha = 255 - alpha;

                // 1. Blend Y plane (BT.601 Y formula: Y = ((66*R + 129*G + 25*B + 128) >> 8) + 16)
                let cursor_y = (((u32::from(r) * 66 + u32::from(g) * 129 + u32::from(b) * 25 + 128) >> 8) + 16) as u8;
                let y_idx = screen_y_usize * dst_w + screen_x_usize;
                let bg_y = u32::from(self.y[y_idx]);
                self.y[y_idx] = ((u32::from(cursor_y) * alpha + bg_y * inv_alpha) / 255).clamp(16, 235) as u8;

                // 2. Blend U and V planes (subsampled 2x2)
                let uv_x = screen_x_usize / 2;
                let uv_y = screen_y_usize / 2;
                let uv_idx = uv_y * (dst_w / 2) + uv_x;

                let r_i32 = i32::from(r);
                let g_i32 = i32::from(g);
                let b_i32 = i32::from(b);

                let cursor_u = (((r_i32 * -38 - g_i32 * 74 + b_i32 * 112 + 128) >> 8) + 128) as u8;
                let bg_u = u32::from(self.u[uv_idx]);
                self.u[uv_idx] = ((u32::from(cursor_u) * alpha + bg_u * inv_alpha) / 255).clamp(16, 240) as u8;

                let cursor_v = (((r_i32 * 112 - g_i32 * 94 - b_i32 * 18 + 128) >> 8) + 128) as u8;
                let bg_v = u32::from(self.v[uv_idx]);
                self.v[uv_idx] = ((u32::from(cursor_v) * alpha + bg_v * inv_alpha) / 255).clamp(16, 240) as u8;
            }
        }
    }

    fn blend_cursor_nv12_impl(
        &mut self,
        cx: i32,
        cy: i32,
        pointer_shape: &[u8],
        cw: u32,
        ch: u32,
        pitch: u32,
        pointer_type: u32,
    ) {
        let dst_w = self.width;
        let dst_h = self.height;

        let shape_pitch = pitch as usize;
        let y_plane_size = dst_w * dst_h;

        for y in 0..ch as i32 {
            let screen_y = cy + y;
            if screen_y < 0 || screen_y >= dst_h as i32 {
                continue;
            }
            let screen_y_usize = screen_y as usize;

            for x in 0..cw as i32 {
                let screen_x = cx + x;
                if screen_x < 0 || screen_x >= dst_w as i32 {
                    continue;
                }
                let screen_x_usize = screen_x as usize;

                let (r, g, b, a) = if pointer_type == 2 {
                    // Type 2: Color (BGRA)
                    let src_offset = y as usize * shape_pitch + x as usize * 4;
                    if src_offset + 3 >= pointer_shape.len() {
                        continue;
                    }
                    let b = pointer_shape[src_offset];
                    let g = pointer_shape[src_offset + 1];
                    let r = pointer_shape[src_offset + 2];
                    let a = pointer_shape[src_offset + 3];
                    (r, g, b, a)
                } else if pointer_type == 4 {
                    // Type 4: Masked Color
                    let src_offset = y as usize * shape_pitch + x as usize * 4;
                    if src_offset + 3 >= pointer_shape.len() {
                        continue;
                    }
                    let mask_alpha = pointer_shape[src_offset + 3];
                    if mask_alpha != 0 {
                        let b = pointer_shape[src_offset];
                        let g = pointer_shape[src_offset + 1];
                        let r = pointer_shape[src_offset + 2];
                        (r, g, b, 255)
                    } else {
                        continue;
                    }
                } else if pointer_type == 1 {
                    // Type 1: Monochrome cursor
                    let and_y_offset = y as usize * shape_pitch;
                    let xor_y_offset = (y as usize + ch as usize) * shape_pitch;
                    let byte_x = x as usize / 8;
                    let bit_x = 7 - (x % 8);

                    if xor_y_offset + byte_x >= pointer_shape.len() {
                        continue;
                    }

                    let and_bit = (pointer_shape[and_y_offset + byte_x] >> bit_x) & 1;
                    let xor_bit = (pointer_shape[xor_y_offset + byte_x] >> bit_x) & 1;

                    match (and_bit, xor_bit) {
                        (0, 0) => (0, 0, 0, 255),       // Black
                        (0, 1) => (255, 255, 255, 255), // White
                        (1, 0) => continue,             // Transparent (skip blending)
                        (1, 1) => {
                            // Inverted: Invert the Y plane in nv12_buf
                            let y_idx = screen_y_usize * dst_w + screen_x_usize;
                            self.nv12_buf[y_idx] = 255 - self.nv12_buf[y_idx];
                            continue;
                        }
                        _ => unreachable!(),
                    }
                } else {
                    continue;
                };

                if a == 0 {
                    continue;
                }

                // Blend factor (0..255)
                let alpha = u32::from(a);
                let inv_alpha = 255 - alpha;

                // 1. Blend Y plane (BT.601 Y formula: Y = ((66*R + 129*G + 25*B + 128) >> 8) + 16)
                let cursor_y = (((u32::from(r) * 66 + u32::from(g) * 129 + u32::from(b) * 25 + 128) >> 8) + 16) as u8;
                let y_idx = screen_y_usize * dst_w + screen_x_usize;
                let bg_y = u32::from(self.nv12_buf[y_idx]);
                self.nv12_buf[y_idx] = ((u32::from(cursor_y) * alpha + bg_y * inv_alpha) / 255).clamp(16, 235) as u8;

                // 2. Blend U and V planes (subsampled 2x2, interleaved NV12)
                let uv_x = screen_x_usize / 2;
                let uv_y = screen_y_usize / 2;
                let u_idx = y_plane_size + uv_y * dst_w + uv_x * 2;
                let v_idx = u_idx + 1;

                let r_i32 = i32::from(r);
                let g_i32 = i32::from(g);
                let b_i32 = i32::from(b);

                let cursor_u = (((r_i32 * -38 - g_i32 * 74 + b_i32 * 112 + 128) >> 8) + 128) as u8;
                let bg_u = u32::from(self.nv12_buf[u_idx]);
                self.nv12_buf[u_idx] = ((u32::from(cursor_u) * alpha + bg_u * inv_alpha) / 255).clamp(16, 240) as u8;

                let cursor_v = (((r_i32 * 112 - g_i32 * 94 - b_i32 * 18 + 128) >> 8) + 128) as u8;
                let bg_v = u32::from(self.nv12_buf[v_idx]);
                self.nv12_buf[v_idx] = ((u32::from(cursor_v) * alpha + bg_v * inv_alpha) / 255).clamp(16, 240) as u8;
            }
        }
    }

    pub fn convert_block_bgra(
        &mut self,
        bgra: &[u8],
        bgra_w: usize,
        bx: usize,
        by: usize,
        block_w: usize,
        block_h: usize,
    ) {
        let x_start = bx * 64;
        let y_start = by * 64;
        let stride = bgra_w * 4;
        let uv_w = self.width / 2;
        
        let bgra_ptr = bgra.as_ptr();
        let y_ptr = self.y.as_mut_ptr();
        let u_ptr = self.u.as_mut_ptr();
        let v_ptr = self.v.as_mut_ptr();
        
        unsafe {
            for r in (0..block_h).step_by(2) {
                let curr_y = y_start + r;
                let mut p0 = bgra_ptr.add(curr_y * stride + x_start * 4);
                let mut p1 = p0.add(stride);
                
                let mut py0 = y_ptr.add(curr_y * self.width + x_start);
                let mut py1 = py0.add(self.width);
                
                let mut pu = u_ptr.add((curr_y / 2) * uv_w + x_start / 2);
                let mut pv = v_ptr.add((curr_y / 2) * uv_w + x_start / 2);
                
                for _ in 0..(block_w / 2) {
                    let px00 = p0.cast::<u32>().read_unaligned();
                    let px01 = p0.add(4).cast::<u32>().read_unaligned();
                    let px10 = p1.cast::<u32>().read_unaligned();
                    let px11 = p1.add(4).cast::<u32>().read_unaligned();
                    
                    let b00 = px00 & 0xFF;
                    let g00 = (px00 >> 8) & 0xFF;
                    let r00 = (px00 >> 16) & 0xFF;
                    
                    let b01 = px01 & 0xFF;
                    let g01 = (px01 >> 8) & 0xFF;
                    let r01 = (px01 >> 16) & 0xFF;
                    
                    let b10 = px10 & 0xFF;
                    let g10 = (px10 >> 8) & 0xFF;
                    let r10 = (px10 >> 16) & 0xFF;
                    
                    let b11 = px11 & 0xFF;
                    let g11 = (px11 >> 8) & 0xFF;
                    let r11 = (px11 >> 16) & 0xFF;
                    
                    let y00 = ((66 * r00 + 129 * g00 + 25 * b00 + 128) >> 8) + 16;
                    let y01 = ((66 * r01 + 129 * g01 + 25 * b01 + 128) >> 8) + 16;
                    let y10 = ((66 * r10 + 129 * g10 + 25 * b10 + 128) >> 8) + 16;
                    let y11 = ((66 * r11 + 129 * g11 + 25 * b11 + 128) >> 8) + 16;
                    
                    *py0 = y00 as u8;
                    *py0.add(1) = y01 as u8;
                    *py1 = y10 as u8;
                    *py1.add(1) = y11 as u8;
                    
                    let avg_r = ((r00 + r01 + r10 + r11) >> 2) as i32;
                    let avg_g = ((g00 + g01 + g10 + g11) >> 2) as i32;
                    let avg_b = ((b00 + b01 + b10 + b11) >> 2) as i32;
                    
                    let u_val = ((-38 * avg_r - 74 * avg_g + 112 * avg_b + 128) >> 8) + 128;
                    let v_val = ((112 * avg_r - 94 * avg_g - 18 * avg_b + 128) >> 8) + 128;
                    
                    *pu = u_val as u8;
                    *pv = v_val as u8;
                    
                    p0 = p0.add(8);
                    p1 = p1.add(8);
                    py0 = py0.add(2);
                    py1 = py1.add(2);
                    pu = pu.add(1);
                    pv = pv.add(1);
                }
            }
        }
    }
}

/// openh264 0.6's `YUVSource` trait (dimensions + strides + y/u/v accessors).
impl openh264::formats::YUVSource for Yuv420Planes {
    fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    fn strides(&self) -> (usize, usize, usize) {
        (self.width, self.width / 2, self.width / 2)
    }

    fn y(&self) -> &[u8] {
        &self.y
    }

    fn u(&self) -> &[u8] {
        &self.u
    }

    fn v(&self) -> &[u8] {
        &self.v
    }
}
