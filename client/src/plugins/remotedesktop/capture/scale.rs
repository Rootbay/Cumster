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
    dst.par_chunks_exact_mut(dst_w * 4)
        .enumerate()
        .for_each(|(i, dst_row)| {
            let src_y = ((i * src_h) / dst_h).min(src_h - 1);
            let src_row_start = src_y * src_w * 4;
            let src_row = &src[src_row_start..src_row_start + src_w * 4];

            for j in 0..dst_w {
                let src_x = ((j * src_w) / dst_w).min(src_w - 1);
                unsafe {
                    *dst_row.as_mut_ptr().add(j * 4).cast::<u32>() = 
                        *src_row.as_ptr().add(src_x * 4).cast::<u32>();
                }
            }
        });
}
