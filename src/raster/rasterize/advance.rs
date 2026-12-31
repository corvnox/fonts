// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Scaled advance computation for resolved glyph ids.

use swash::FontRef;

use crate::raster::glyph::sanitize_advance;

/// Returns the scaled advance for `glyph_id`, clamped to a finite non-negative value.
pub(super) fn glyph_advance(font: &FontRef<'_>, ppem: f32, glyph_id: u16) -> f32 {
    let advance = font.glyph_metrics(&[]).scale(ppem).advance_width(glyph_id);
    sanitize_advance(advance)
}
