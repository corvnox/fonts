// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Glyph rasterization and cluster composition.

mod compose;
mod glyph;
mod marks;
mod rasterize;

pub(crate) use compose::compose_cluster;
pub use glyph::RasterGlyph;
pub(crate) use glyph::{ShapedGlyph, replacement_box, sanitize_advance, sanitize_offset};
pub(crate) use rasterize::rasterize_id;

#[cfg(test)]
mod tests;
