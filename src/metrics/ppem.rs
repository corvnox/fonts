// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Pixel-per-em size normalization.

use swash::FontRef;

use crate::load::MAX_PX_SIZE;

/// Computes the pixel-per-em rasterization size for a requested `px_size`.
///
/// `px_size` is the font's em size in pixels (matching common terminal and
/// desktop font-size conventions). The result is clamped to a positive,
/// bounded range so malformed fonts cannot request unbounded rasterization.
pub(crate) fn effective_ppem(_font: &FontRef<'_>, px_size: f32) -> f32 {
    if px_size.is_finite() && px_size > 0.0 {
        px_size.clamp(0.01, MAX_PX_SIZE * 4.0)
    } else {
        0.01
    }
}
