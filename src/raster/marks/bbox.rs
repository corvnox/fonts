// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integer bounding boxes over rasterized masks.

use crate::raster::rasterize::RasterMask;

/// Axis-aligned pixel bounds in cluster coordinates (y down).
#[derive(Clone, Copy)]
pub(crate) struct Bbox {
    pub(crate) left: i64,
    pub(crate) top: i64,
    pub(crate) right: i64,
    pub(crate) bottom: i64,
}

impl Bbox {
    pub(crate) fn of(mask: &RasterMask) -> Option<Self> {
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

    pub(crate) fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    pub(crate) fn center_x(self) -> f64 {
        (self.left as f64 + self.right as f64) / 2.0
    }

    pub(crate) fn height(self) -> u32 {
        u32::try_from(self.bottom.saturating_sub(self.top)).unwrap_or(u32::MAX)
    }
}
