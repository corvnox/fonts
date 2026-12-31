// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Hinted swash scaling and grayscale (`Format::Alpha`) glyph rasterization.

mod advance;
mod mask;
mod render;
mod resolve;

pub(crate) use mask::RasterMask;
pub(crate) use render::rasterize_mask;
pub(crate) use resolve::rasterize_id;
