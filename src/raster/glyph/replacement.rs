// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Synthetic hollow-box replacement glyph.

use super::limits::MAX_REPLACEMENT_DIM;
use super::rasterized::RasterGlyph;

/// Builds a hollow-box replacement glyph sized to one terminal cell.
///
/// The box is positioned at the top-left of the cell; `top` is expressed
/// relative to the baseline (`-ascent`). `advance` is the cell width.
pub(crate) fn replacement_box(cell_width: u32, cell_height: u32, ascent: u32) -> RasterGlyph {
    let width = cell_width.clamp(1, MAX_REPLACEMENT_DIM);
    let height = cell_height.clamp(1, MAX_REPLACEMENT_DIM);
    let len = (width as usize).saturating_mul(height as usize);
    let mut coverage = vec![0_u8; len];
    for y in 0..height {
        for x in 0..width {
            let on_border = x == 0 || y == 0 || x + 1 == width || y + 1 == height;
            if on_border {
                let index = (y as usize) * (width as usize) + (x as usize);
                if let Some(pixel) = coverage.get_mut(index) {
                    *pixel = 255;
                }
            }
        }
    }
    let top = i32::try_from(ascent).map_or(i32::MIN, |value| -value);
    RasterGlyph {
        width,
        height,
        left: 0,
        top,
        advance: cell_width as f32,
        coverage,
    }
}
