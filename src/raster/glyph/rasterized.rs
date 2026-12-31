// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Rasterized glyph bitmap type and coordinate conventions.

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
