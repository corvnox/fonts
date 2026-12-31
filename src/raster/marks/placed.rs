// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Rasterized glyph placement record used during cluster composition.

use crate::raster::rasterize::RasterMask;

/// A rasterized glyph placed in cluster coordinates.
pub(crate) struct Placed {
    pub(crate) mask: RasterMask,
    pub(crate) glyph_id: u16,
    pub(crate) is_mark: bool,
}
