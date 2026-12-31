// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Combining-mark plausibility check and re-centering.

use swash::FontRef;
use swash::scale::ScaleContext;

use super::bbox::Bbox;
use super::placed::Placed;
use crate::raster::rasterize::rasterize_mask;

/// Re-centers a mark over `base` when its shaped position is implausible.
pub(crate) fn adjust_mark_if_needed(
    context: &mut ScaleContext,
    font: &FontRef<'_>,
    item: &mut Placed,
    base: Bbox,
    ppem: f32,
) {
    let Some(mark) = Bbox::of(&item.mask) else {
        return;
    };
    let below = (mark.top + mark.bottom) > (base.top + base.bottom);
    if mark_is_plausible(mark, base, below) {
        return;
    }
    let Some(raw) = rasterize_mask(context, font, item.glyph_id, ppem, (0.0, 0.0)) else {
        return;
    };
    let Some(raw_bbox) = Bbox::of(&raw) else {
        return;
    };
    let dx = (base.center_x() - raw_bbox.center_x()) as f32;
    let desired_top = if below {
        base.bottom
    } else {
        base.top.saturating_sub(i64::from(raw.height))
    };
    let dy = (raw_bbox.top - desired_top) as f32;
    if let Some(adjusted) = rasterize_mask(context, font, item.glyph_id, ppem, (dx, dy))
        && !adjusted.is_empty()
    {
        item.mask = adjusted;
    }
}

fn mark_is_plausible(mark: Bbox, base: Bbox, below: bool) -> bool {
    let overlaps = mark.right > base.left - 1 && mark.left < base.right + 1;
    if !overlaps {
        return false;
    }
    let height = i64::from(mark.height()).max(2) + 2;
    if below {
        mark.top.saturating_sub(base.bottom) <= height
    } else {
        base.top.saturating_sub(mark.bottom) <= height
    }
}
