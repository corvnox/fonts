// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Replacement character and synthetic box fallback.

use swash::scale::ScaleContext;
use swash::shape::ShapeContext;

use super::raster::try_single;
use crate::load::LoadedFont;
use crate::metrics::FontMetrics;
use crate::raster::{RasterGlyph, replacement_box};

/// Replacement characters tried, in order, when the font chain lacks ink.
const MISSING_REPLACEMENTS: [char; 2] = ['\u{FFFD}', '?'];

pub(super) fn replacement_glyph(
    fonts: &[LoadedFont],
    shape_context: &mut ShapeContext,
    scale_context: &mut ScaleContext,
    ppem: f32,
    metrics: FontMetrics,
) -> RasterGlyph {
    for alt in MISSING_REPLACEMENTS {
        if let Some(glyph) = try_single(alt, fonts, shape_context, scale_context, ppem)
            && glyph.coverage.iter().any(|&coverage| coverage > 0)
        {
            return glyph;
        }
    }
    replacement_box(metrics.cell_width, metrics.cell_height, metrics.ascent)
}
