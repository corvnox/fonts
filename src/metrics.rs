// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integer terminal cell metrics derived from scaled font metrics.

use ab_glyph::{Font, FontArc, PxScale, ScaleFont};

/// Rounded cell geometry for a [`crate::FontEngine`] at a fixed pixel size.
///
/// Every field is a whole number of pixels, computed once from the primary
/// font at construction time. `ascent`, `descent`, and `line_gap` are rounded
/// independently, and `cell_height` is `max(1, ascent + descent + line_gap)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FontMetrics {
    /// Fixed cell width in pixels: the rounded advance of a probe glyph
    /// (`M`, then `0`, `W`, space, `A`, `x`), falling back to `0.6 * px_size`.
    pub cell_width: u32,
    /// Cell height in pixels; always at least `1`.
    pub cell_height: u32,
    /// Distance in pixels from the top of the cell to the baseline.
    pub ascent: u32,
    /// Distance in pixels from the baseline to the bottom of the descender area.
    pub descent: u32,
    /// Extra vertical spacing in pixels between rows (font line gap, clamped at zero).
    pub line_gap: u32,
    /// Pixel size (font scale height) the metrics were computed at.
    pub px_size: f32,
}

/// Computes deterministic integer metrics for `primary` at `px_size`.
pub(crate) fn compute_metrics(primary: &FontArc, px_size: f32) -> FontMetrics {
    let scaled = primary.as_scaled(PxScale::from(px_size));
    let ascent = round_non_negative(scaled.ascent());
    let descent = round_non_negative(-scaled.descent());
    let line_gap = round_non_negative(scaled.line_gap());
    let cell_height = ascent
        .saturating_add(descent)
        .saturating_add(line_gap)
        .max(1);
    FontMetrics {
        cell_width: cell_width_px(primary, px_size),
        cell_height,
        ascent,
        descent,
        line_gap,
        px_size,
    }
}

/// Picks a representative advance for the fixed terminal cell.
fn cell_width_px(font: &FontArc, px_size: f32) -> u32 {
    let scaled = font.as_scaled(PxScale::from(px_size));
    for probe in ['M', '0', 'W', ' ', 'A', 'x'] {
        let id = font.glyph_id(probe);
        if id.0 != 0 {
            let advance = scaled.h_advance(id);
            if advance.is_finite() && advance > 0.0 {
                return round_non_negative(advance).max(1);
            }
        }
    }
    round_non_negative(px_size * 0.6).max(1)
}

/// Rounds a finite positive value to `u32`, mapping non-positive/NaN values to `0`.
fn round_non_negative(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        value.round().clamp(0.0, u32::MAX as f32) as u32
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_clamps_degenerate_values() {
        assert_eq!(round_non_negative(12.4), 12);
        assert_eq!(round_non_negative(12.6), 13);
        assert_eq!(round_non_negative(0.0), 0);
        assert_eq!(round_non_negative(-3.0), 0);
        assert_eq!(round_non_negative(f32::NAN), 0);
        assert_eq!(round_non_negative(f32::INFINITY), 0);
    }
}
