// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Blank glyph construction.

use super::rasterized::RasterGlyph;
use super::sanitize::sanitize_advance;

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
