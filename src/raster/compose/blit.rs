// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Coverage blitting into the composed cluster bitmap.

use crate::raster::marks::Bbox;
use crate::raster::rasterize::RasterMask;

pub(super) fn blit_mask(dest: &mut [u8], dest_width: u32, mask: &RasterMask, origin: Bbox) {
    let Ok(width) = usize::try_from(mask.width) else {
        return;
    };
    let Some(dx) = i64::from(mask.left).checked_sub(origin.left) else {
        return;
    };
    let Some(dy) = i64::from(mask.top).checked_sub(origin.top) else {
        return;
    };
    let (Ok(dx), Ok(dy)) = (usize::try_from(dx), usize::try_from(dy)) else {
        return;
    };
    let dest_width = dest_width as usize;
    for row in 0..mask.height as usize {
        let Some(src_base) = row.checked_mul(width) else {
            return;
        };
        let Some(dst_base) = dy
            .checked_add(row)
            .and_then(|y| y.checked_mul(dest_width))
            .and_then(|base| base.checked_add(dx))
        else {
            return;
        };
        for col in 0..width {
            let Some(src) = mask.coverage.get(src_base + col).copied() else {
                continue;
            };
            if src == 0 {
                continue;
            }
            if let Some(pixel) = dest.get_mut(dst_base + col) {
                *pixel = (*pixel).max(src);
            }
        }
    }
}
