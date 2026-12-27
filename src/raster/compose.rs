// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Composition of shaped cluster glyphs into one integer-bounded coverage bitmap.

use swash::FontRef;
use swash::scale::ScaleContext;

use super::glyph::{MAX_GLYPH_PIXELS, RasterGlyph, ShapedGlyph, blank_glyph, sanitize_advance};
use super::marks::{Bbox, Placed, adjust_mark_if_needed};
use super::rasterize::{RasterMask, rasterize_mask};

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

fn merge_masks(placed: Vec<Placed>, advance: f32) -> Option<RasterGlyph> {
    let mut bounds: Option<Bbox> = None;
    for item in &placed {
        if let Some(bbox) = Bbox::of(&item.mask) {
            bounds = Some(match bounds {
                Some(current) => current.union(bbox),
                None => bbox,
            });
        }
    }
    let Some(bounds) = bounds else {
        return Some(blank_glyph(advance));
    };
    let width = u32::try_from(bounds.right.checked_sub(bounds.left)?).ok()?;
    let height = u32::try_from(bounds.bottom.checked_sub(bounds.top)?).ok()?;
    let pixels = u64::from(width).checked_mul(u64::from(height))?;
    if pixels == 0 || pixels > MAX_GLYPH_PIXELS {
        return None;
    }
    let len = usize::try_from(pixels).ok()?;
    let mut coverage = vec![0_u8; len];
    for item in &placed {
        blit_mask(&mut coverage, width, &item.mask, bounds);
    }
    Some(RasterGlyph {
        width,
        height,
        left: i32::try_from(bounds.left).ok()?,
        top: i32::try_from(bounds.top).ok()?,
        advance,
        coverage,
    })
}

fn blit_mask(dest: &mut [u8], dest_width: u32, mask: &RasterMask, origin: Bbox) {
    let Ok(width) = usize::try_from(mask.width) else {
        return;
    };
    let Some(dx) = i64::from(mask.left).checked_sub(origin.left) else {
        return;
    };
    let Some(dy) = i64::from(mask.top).checked_sub(origin.top) else {
        return;
    };
    let (Ok(dx), Ok(dy)) = (usize::try_from(dx), usize::try_from(dy)) else {
        return;
    };
    let dest_width = dest_width as usize;
    for row in 0..mask.height as usize {
        let Some(src_base) = row.checked_mul(width) else {
            return;
        };
        let Some(dst_base) = dy
            .checked_add(row)
            .and_then(|y| y.checked_mul(dest_width))
            .and_then(|base| base.checked_add(dx))
        else {
            return;
        };
        for col in 0..width {
            let Some(src) = mask.coverage.get(src_base + col).copied() else {
                continue;
            };
            if src == 0 {
                continue;
            }
            if let Some(pixel) = dest.get_mut(dst_base + col) {
                *pixel = (*pixel).max(src);
            }
        }
    }
}
