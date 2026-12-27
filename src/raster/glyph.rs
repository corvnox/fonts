// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Rasterized glyph type, affine coordinate convention, and blank/box sprites.

/// Maximum number of pixels in one rasterized glyph bitmap (32 MiB of coverage).
pub(crate) const MAX_GLYPH_PIXELS: u64 = 32 * 1024 * 1024;

/// Largest width or height of a synthetic replacement box, bounding its memory.
pub(super) const MAX_REPLACEMENT_DIM: u32 = 4096;

/// A single glyph or grapheme cluster rasterized at the engine's pixel size.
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

/// Blank glyph with no bitmap pixels and the given pen advance.
pub(crate) fn blank_glyph(advance: f32) -> RasterGlyph {
    RasterGlyph {
        width: 0,
        height: 0,
        left: 0,
        top: 0,
        advance: sanitize_advance(advance),
        coverage: Vec::new(),
    }
}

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

/// One positioned glyph produced by shaping a cluster.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShapedGlyph {
    /// Swash glyph identifier.
    pub(crate) glyph_id: u16,
    /// Horizontal offset relative to the current pen position.
    pub(crate) x: f32,
    /// Vertical offset in swash's y-up baseline coordinates.
    pub(crate) y: f32,
    /// Pen advance after this glyph.
    pub(crate) advance: f32,
    /// Whether shaping attached this glyph as a combining mark.
    pub(crate) is_mark: bool,
}

/// Clamps a pen advance to a finite non-negative value.
pub(crate) fn sanitize_advance(advance: f32) -> f32 {
    if advance.is_finite() && advance > 0.0 {
        advance
    } else {
        0.0
    }
}

/// Signed finite value or zero, used for rasterizer offsets.
pub(crate) fn sanitize_offset(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(-1_000_000.0, 1_000_000.0)
    } else {
        0.0
    }
}
