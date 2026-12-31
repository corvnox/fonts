// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Rasterized glyph type, affine coordinate convention, and blank/box sprites.

mod blank;
mod limits;
mod rasterized;
mod replacement;
mod sanitize;
mod shaped;

pub(crate) use blank::blank_glyph;
pub(crate) use limits::MAX_GLYPH_PIXELS;
#[cfg(test)]
pub(super) use limits::MAX_REPLACEMENT_DIM;
pub use rasterized::RasterGlyph;
pub(crate) use replacement::replacement_box;
pub(crate) use sanitize::{sanitize_advance, sanitize_offset};
pub(crate) use shaped::ShapedGlyph;
