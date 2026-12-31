// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cell width selection from advances.

use swash::FontRef;

use super::rounding::ceil_non_negative;

/// Picks a representative advance for the fixed terminal cell.
pub(super) fn cell_width_px(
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
