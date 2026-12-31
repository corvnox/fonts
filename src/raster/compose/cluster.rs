// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Shaped cluster rasterization and mark adjustment.

use swash::FontRef;
use swash::scale::ScaleContext;

use super::merge::merge_masks;
use crate::raster::glyph::{RasterGlyph, ShapedGlyph, blank_glyph, sanitize_advance};
use crate::raster::marks::{Bbox, Placed, adjust_mark_if_needed};
use crate::raster::rasterize::rasterize_mask;

/// Rasterizes shaped glyphs at hinted `ppem` and merges them into one bitmap.
///
/// Glyph advances form the cluster advance. Combining marks rejected by the
/// plausibility heuristic are re-centered over the base glyph ink instead of
/// drifting outside the cell.
pub(crate) fn compose_cluster(
    context: &mut ScaleContext,
    font: &FontRef<'_>,
    glyphs: &[ShapedGlyph],
    ppem: f32,
) -> Option<RasterGlyph> {
    let mut placed = Vec::with_capacity(glyphs.len());
    let mut pen = 0.0_f32;
    for glyph in glyphs {
        let mask = rasterize_mask(
            context,
            font,
            glyph.glyph_id,
            ppem,
            (pen + glyph.x, glyph.y),
        )?;
        if !mask.is_empty() {
            placed.push(Placed {
                mask,
                glyph_id: glyph.glyph_id,
                is_mark: glyph.is_mark,
            });
        }
        pen += sanitize_advance(glyph.advance);
    }
    let advance = sanitize_advance(pen);
    if placed.is_empty() {
        return Some(blank_glyph(advance));
    }
    let base = placed
        .iter()
        .filter(|item| !item.is_mark)
        .filter_map(|item| Bbox::of(&item.mask))
        .reduce(Bbox::union);
    if let Some(base) = base {
        for item in placed.iter_mut().filter(|item| item.is_mark) {
            adjust_mark_if_needed(context, font, item, base, ppem);
        }
    }
    merge_masks(placed, advance)
}
