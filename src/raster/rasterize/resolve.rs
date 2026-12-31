// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Rasterization of an already resolved glyph id.

use swash::FontRef;
use swash::scale::ScaleContext;

use super::advance::glyph_advance;
use super::render::rasterize_mask;
use crate::raster::glyph::RasterGlyph;

/// Rasterizes an already resolved glyph id at the baseline origin.
pub(crate) fn rasterize_id(
    context: &mut ScaleContext,
    font: &FontRef<'_>,
    glyph_id: u16,
    ppem: f32,
) -> Option<RasterGlyph> {
    let advance = glyph_advance(font, ppem, glyph_id);
    let mask = rasterize_mask(context, font, glyph_id, ppem, (0.0, 0.0))?;
    Some(mask.into_glyph(advance))
}
