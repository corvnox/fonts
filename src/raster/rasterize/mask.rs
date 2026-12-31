// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Alpha coverage mask produced by the rasterizer.

use crate::raster::glyph::{RasterGlyph, sanitize_advance};

/// An alpha coverage bitmap with integer placement from the rasterizer bounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RasterMask {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) left: i32,
    pub(crate) top: i32,
    pub(crate) coverage: Vec<u8>,
}

impl RasterMask {
    pub(crate) fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub(crate) fn into_glyph(self, advance: f32) -> RasterGlyph {
        RasterGlyph {
            width: self.width,
            height: self.height,
            left: self.left,
            top: self.top,
            advance: sanitize_advance(advance),
            coverage: self.coverage,
        }
    }
}
