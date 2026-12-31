// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Union bounds and coverage allocation for composed clusters.

use super::blit::blit_mask;
use crate::raster::glyph::{MAX_GLYPH_PIXELS, RasterGlyph, blank_glyph};
use crate::raster::marks::{Bbox, Placed};

pub(super) fn merge_masks(placed: Vec<Placed>, advance: f32) -> Option<RasterGlyph> {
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
