// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integer terminal cell metrics derived from scaled font metrics.

use swash::FontRef;

use crate::load::MAX_PX_SIZE;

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

/// Computes the pixel-per-em rasterization size for a nominal `px_size`.
///
/// The nominal size is interpreted as the font's ascent plus descent height,
/// matching the historical API and keeping chrome/terminal text sizes stable.
/// The result is clamped to a positive, bounded range so malformed fonts cannot
/// request unbounded rasterization.
pub(crate) fn effective_ppem(font: &FontRef<'_>, px_size: f32) -> f32 {
    let raw = font.metrics(&[]);
    let upem = f32::from(raw.units_per_em);
    let height = raw.ascent + raw.descent;
    let ppem = if upem > 0.0 && height.is_finite() && height > 0.0 {
        px_size * upem / height
    } else {
        px_size
    };
    if ppem.is_finite() && ppem > 0.0 {
        ppem.clamp(0.01, MAX_PX_SIZE * 4.0)
    } else {
        px_size.clamp(0.01, MAX_PX_SIZE * 4.0)
    }
}

/// Computes deterministic integer metrics for `primary` at `px_size`.
pub(crate) fn compute_metrics(primary: &FontRef<'_>, px_size: f32, ppem: f32) -> FontMetrics {
    let raw = primary.metrics(&[]);
    let scaled = raw.scale(ppem);
    let ascent = round_non_negative(scaled.ascent);
    let descent = round_non_negative(scaled.descent);
    let line_gap = round_non_negative(scaled.leading);
    let cell_height = ascent
        .saturating_add(descent)
        .saturating_add(line_gap)
        .max(1);
    FontMetrics {
        cell_width: cell_width_px(primary, &scaled, px_size, ppem, raw.is_monospace),
        cell_height,
        ascent,
        descent,
        line_gap,
        px_size,
    }
}

/// Picks a representative advance for the fixed terminal cell.
fn cell_width_px(
    font: &FontRef<'_>,
    scaled: &swash::Metrics,
    px_size: f32,
    ppem: f32,
    monospace: bool,
) -> u32 {
    let glyph_metrics = font.glyph_metrics(&[]).scale(ppem);
    let charmap = font.charmap();
    let mut max_advance = if monospace && scaled.max_width.is_finite() && scaled.max_width > 0.0 {
        scaled.max_width as f64
    } else {
        0.0
    };
    if monospace {
        for code in 0x20_u8..=0x7e {
            let id = charmap.map(char::from(code));
            if id != 0 {
                let advance = glyph_metrics.advance_width(id);
                if advance.is_finite() && advance > 0.0 {
                    max_advance = max_advance.max(f64::from(advance));
                }
            }
        }
        if max_advance > 0.0 {
            return ceil_non_negative(max_advance).max(1);
        }
    }
    for probe in ['M', '0', 'W', ' ', 'A', 'x'] {
        let id = charmap.map(probe);
        if id != 0 {
            let advance = glyph_metrics.advance_width(id);
            if advance.is_finite() && advance > 0.0 {
                return ceil_non_negative(f64::from(advance)).max(1);
            }
        }
    }
    ceil_non_negative(f64::from(px_size) * 0.6).max(1)
}

/// Rounds a finite positive value to `u32`, mapping non-positive/NaN values to `0`.
fn round_non_negative(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        value.round().clamp(0.0, u32::MAX as f32) as u32
    } else {
        0
    }
}

/// Ceils a finite positive value to `u32`, mapping non-positive/NaN values to `0`.
fn ceil_non_negative(value: f64) -> u32 {
    if value.is_finite() && value > 0.0 {
        value.ceil().clamp(0.0, f64::from(u32::MAX)) as u32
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

    #[test]
    fn ceil_never_undercuts_positive_advances() {
        assert_eq!(ceil_non_negative(8.0), 8);
        assert_eq!(ceil_non_negative(8.01), 9);
        assert_eq!(ceil_non_negative(0.0), 0);
        assert_eq!(ceil_non_negative(-1.0), 0);
        assert_eq!(ceil_non_negative(f64::NAN), 0);
        assert_eq!(ceil_non_negative(f64::INFINITY), 0);
    }
}
