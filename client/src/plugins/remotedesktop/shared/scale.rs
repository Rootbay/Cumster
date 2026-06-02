use rayon::prelude::*;

#[inline]
pub fn nearest_neighbor_scale(
    src: &[u8],
    src_w: usize,
    src_h: usize,
    dst: &mut [u8],
    dst_w: usize,
    dst_h: usize,
) {
    // Pre-calculate horizontal pixel offsets to eliminate expensive division from the hot inner loop
    let x_map: Vec<usize> = (0..dst_w)
        .map(|j| ((j * src_w) / dst_w).min(src_w - 1) * 4)
        .collect();

    dst.par_chunks_exact_mut(dst_w * 4)
        .enumerate()
        .for_each(|(i, dst_row)| {
            let src_y = ((i * src_h) / dst_h).min(src_h - 1);
            let src_row_start = src_y * src_w * 4;
            let src_row = &src[src_row_start..src_row_start + src_w * 4];

            for j in 0..dst_w {
                let src_x_offset = x_map[j];
                unsafe {
                    *dst_row.as_mut_ptr().add(j * 4).cast::<u32>() = 
                        *src_row.as_ptr().add(src_x_offset).cast::<u32>();
                }
            }
        });
}

pub fn bilinear_scale(
    src: &[u8],
    src_w: usize,
    src_h: usize,
    dst: &mut [u8],
    dst_w: usize,
    dst_h: usize,
) {
    let x_ratio = if dst_w > 1 { (src_w - 1) as f32 / (dst_w - 1) as f32 } else { 0.0 };
    let y_ratio = if dst_h > 1 { (src_h - 1) as f32 / (dst_h - 1) as f32 } else { 0.0 };

    dst.par_chunks_exact_mut(dst_w * 4)
        .enumerate()
        .for_each(|(i, dst_row)| {
            let y_val = i as f32 * y_ratio;
            let y_low = y_val.floor() as usize;
            let y_high = (y_low + 1).min(src_h - 1);
            let y_weight = y_val - y_low as f32;

            let row_low_offset = y_low * src_w * 4;
            let row_high_offset = y_high * src_w * 4;

            for j in 0..dst_w {
                let x_val = j as f32 * x_ratio;
                let x_low = x_val.floor() as usize;
                let x_high = (x_low + 1).min(src_w - 1);
                let x_weight = x_val - x_low as f32;

                let idx_ll = row_low_offset + x_low * 4;
                let idx_lh = row_low_offset + x_high * 4;
                let idx_hl = row_high_offset + x_low * 4;
                let idx_hh = row_high_offset + x_high * 4;

                let w_ll = (1.0 - x_weight) * (1.0 - y_weight);
                let w_lh = x_weight * (1.0 - y_weight);
                let w_hl = (1.0 - x_weight) * y_weight;
                let w_hh = x_weight * y_weight;

                unsafe {
                    let dst_pixel = dst_row.as_mut_ptr().add(j * 4);
                    
                    // Channel 0 (Blue)
                    let b = src[idx_ll] as f32 * w_ll
                        + src[idx_lh] as f32 * w_lh
                        + src[idx_hl] as f32 * w_hl
                        + src[idx_hh] as f32 * w_hh;
                    *dst_pixel = b.round().clamp(0.0, 255.0) as u8;

                    // Channel 1 (Green)
                    let g = src[idx_ll + 1] as f32 * w_ll
                        + src[idx_lh + 1] as f32 * w_lh
                        + src[idx_hl + 1] as f32 * w_hl
                        + src[idx_hh + 1] as f32 * w_hh;
                    *dst_pixel.add(1) = g.round().clamp(0.0, 255.0) as u8;

                    // Channel 2 (Red)
                    let r = src[idx_ll + 2] as f32 * w_ll
                        + src[idx_lh + 2] as f32 * w_lh
                        + src[idx_hl + 2] as f32 * w_hl
                        + src[idx_hh + 2] as f32 * w_hh;
                    *dst_pixel.add(2) = r.round().clamp(0.0, 255.0) as u8;

                    // Channel 3 (Alpha)
                    let a = src[idx_ll + 3] as f32 * w_ll
                        + src[idx_lh + 3] as f32 * w_lh
                        + src[idx_hl + 3] as f32 * w_hl
                        + src[idx_hh + 3] as f32 * w_hh;
                    *dst_pixel.add(3) = a.round().clamp(0.0, 255.0) as u8;
                }
            }
        });
}
