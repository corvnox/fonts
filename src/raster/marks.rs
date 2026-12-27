// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Combining-mark bounds validation and re-centering over base ink.

use swash::FontRef;
use swash::scale::ScaleContext;

use super::rasterize::{RasterMask, rasterize_mask};

/// A rasterized glyph placed in cluster coordinates.
pub(super) struct Placed {
    pub(super) mask: RasterMask,
    pub(super) glyph_id: u16,
    pub(super) is_mark: bool,
}

/// Axis-aligned pixel bounds in cluster coordinates (y down).
#[derive(Clone, Copy)]
pub(super) struct Bbox {
    pub(super) left: i64,
    pub(super) top: i64,
    pub(super) right: i64,
    pub(super) bottom: i64,
}

impl Bbox {
    pub(super) fn of(mask: &RasterMask) -> Option<Self> {
        if mask.is_empty() {
            return None;
        }
        let left = i64::from(mask.left);
        let top = i64::from(mask.top);
        let right = left.checked_add(i64::from(mask.width))?;
        let bottom = top.checked_add(i64::from(mask.height))?;
        Some(Self {
            left,
            top,
            right,
            bottom,
        })
    }

    pub(super) fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    pub(super) fn center_x(self) -> f64 {
        (self.left as f64 + self.right as f64) / 2.0
    }

    pub(super) fn height(self) -> u32 {
        u32::try_from(self.bottom.saturating_sub(self.top)).unwrap_or(u32::MAX)
    }
}

/// Re-centers a mark over `base` when its shaped position is implausible.
pub(super) fn adjust_mark_if_needed(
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
