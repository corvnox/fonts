// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Glyph rasterization into coverage bitmaps plus the synthetic replacement box.

use ab_glyph::{Font, FontArc, PxScale, ScaleFont, point};

/// Maximum number of pixels in one rasterized glyph bitmap (32 MiB of coverage).
const MAX_GLYPH_PIXELS: u64 = 32 * 1024 * 1024;

/// Largest width or height of a synthetic replacement box, bounding its memory.
const MAX_REPLACEMENT_DIM: u32 = 4096;

/// A single glyph rasterized at the engine's pixel size.
///
/// # Coordinate convention
///
/// `left` and `top` are pixel offsets from the baseline origin (the pen
/// position on the baseline) to the top-left corner of the bitmap. X grows to
/// the right and y grows downward, so `top` is normally negative for glyphs
/// that rise above the baseline. To composite bitmap pixel `(gx, gy)` into a
/// terminal cell whose top-left corner is `(cell_x, cell_y)`, draw at:
///
/// ```text
/// x = cell_x + glyph.left + gx
/// y = cell_y + metrics.ascent + glyph.top + gy
/// ```
///
/// # Bitmap
///
/// `coverage` is a row-major, top-to-bottom array of `width * height` linear
/// alpha values: `0` is transparent and `255` is fully covered. Glyphs with no
/// outline (for example the space character) have `width == 0`, `height == 0`,
/// an empty `coverage` vector, and still report a positive `advance`.
#[derive(Debug, Clone, PartialEq)]
pub struct RasterGlyph {
    /// Bitmap width in pixels.
    pub width: u32,
    /// Bitmap height in pixels.
    pub height: u32,
    /// Horizontal offset in pixels from the baseline origin to the bitmap's left edge.
    pub left: i32,
    /// Vertical offset in pixels from the baseline origin to the bitmap's top edge (y down).
    pub top: i32,
    /// Horizontal pen advance in pixels reported by the rasterizing font.
    pub advance: f32,
    /// Row-major coverage values, length `width * height` (empty for blank glyphs).
    pub coverage: Vec<u8>,
}

impl RasterGlyph {
    /// Returns `true` when the glyph has no bitmap pixels (blank or whitespace).
    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Returns the coverage at `(x, y)`, or `0` when the coordinate is outside the bitmap.
    pub fn coverage_at(&self, x: u32, y: u32) -> u8 {
        if x >= self.width || y >= self.height {
            return 0;
        }
        let index = (y as usize)
            .saturating_mul(self.width as usize)
            .saturating_add(x as usize);
        self.coverage.get(index).copied().unwrap_or(0)
    }
}

/// Rasterizes an already resolved glyph id with `font` at `px_size`.
///
/// Callers that walked the font chain already know `id` is non-zero, avoiding
/// a second character-map lookup.
pub(crate) fn rasterize_id(
    font: &FontArc,
    id: ab_glyph::GlyphId,
    px_size: f32,
) -> Option<RasterGlyph> {
    let scale = PxScale::from(px_size);
    let scaled = font.as_scaled(scale);
    let advance_raw = scaled.h_advance(id);
    let advance = if advance_raw.is_finite() && advance_raw > 0.0 {
        advance_raw
    } else {
        0.0
    };
    let glyph = id.with_scale_and_position(scale, point(0.0, 0.0));
    let Some(outlined) = font.outline_glyph(glyph) else {
        let has_bitmap =
            font.glyph_raster_image2(id, u16::MAX).is_some() || font.glyph_svg_image(id).is_some();
        if has_bitmap {
            return None;
        }
        return Some(blank_glyph(advance));
    };
    let bounds = outlined.px_bounds();
    let (min_x, min_y) = (bounds.min.x, bounds.min.y);
    let (width_f, height_f) = (bounds.width(), bounds.height());
    if !(min_x.is_finite() && min_y.is_finite() && width_f.is_finite() && height_f.is_finite()) {
        return None;
    }
    if width_f <= 0.0 || height_f <= 0.0 {
        return Some(blank_glyph(advance));
    }
    let width = width_f.round() as u32;
    let height = height_f.round() as u32;
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 || pixels > MAX_GLYPH_PIXELS {
        return None;
    }
    let Ok(len) = usize::try_from(pixels) else {
        return None;
    };
    let mut coverage = vec![0_u8; len];
    outlined.draw(|x, y, coverage_value| {
        let Some(index) = (y as usize)
            .checked_mul(width as usize)
            .and_then(|row| row.checked_add(x as usize))
        else {
            return;
        };
        if let Some(pixel) = coverage.get_mut(index) {
            *pixel = (coverage_value.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    });
    Some(RasterGlyph {
        width,
        height,
        left: min_x.round() as i32,
        top: min_y.round() as i32,
        advance,
        coverage,
    })
}

/// Builds a hollow-box replacement glyph sized to one terminal cell.
///
/// The box is positioned at the top-left of the cell; `top` is expressed
/// relative to the baseline (`-ascent`). `advance` is the cell width.
pub(crate) fn replacement_box(cell_width: u32, cell_height: u32, ascent: u32) -> RasterGlyph {
    let width = cell_width.clamp(1, MAX_REPLACEMENT_DIM);
    let height = cell_height.clamp(1, MAX_REPLACEMENT_DIM);
    let len = (width as usize) * (height as usize);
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

fn blank_glyph(advance: f32) -> RasterGlyph {
    RasterGlyph {
        width: 0,
        height: 0,
        left: 0,
        top: 0,
        advance,
        coverage: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
