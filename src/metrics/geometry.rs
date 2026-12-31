// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Rounded cell geometry type.

/// Rounded cell geometry for a [`crate::FontEngine`] at a fixed pixel size.
///
/// Every field is a whole number of pixels, computed once from the primary
/// font at construction time. `ascent`, `descent`, and `line_gap` are rounded
/// independently, and `cell_height` is `max(1, ascent + descent + line_gap)`.
/// For monospace faces `cell_width` is the ceiling of the font's maximum
/// advance, so a cell never undercuts a glyph advance; for proportional faces
/// it is the ceiling of a probe advance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FontMetrics {
    /// Fixed cell width in pixels: for monospace fonts, the ceiling of the
    /// maximum glyph advance; otherwise the ceiling of a probe advance
    /// (`M`, then `0`, `W`, space, `A`, `x`), falling back to
    /// `ceil(0.6 * px_size)`. Always at least `1`.
    pub cell_width: u32,
    /// Cell height in pixels; always at least `1`.
    pub cell_height: u32,
    /// Distance in pixels from the top of the cell to the baseline.
    pub ascent: u32,
    /// Distance in pixels from the baseline to the bottom of the descender area.
    pub descent: u32,
    /// Extra vertical spacing in pixels between rows (font line gap, clamped at zero).
    pub line_gap: u32,
    /// Pixel size (nominal line height requested by the caller).
    pub px_size: f32,
}
