// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Mask rendering through swash's hinted scaler.

use swash::FontRef;
use swash::scale::image::Content;
use swash::scale::{Render, ScaleContext, Source, StrikeWith};
use swash::zeno::{Format, Vector};

use super::mask::RasterMask;
use crate::raster::glyph::{MAX_GLYPH_PIXELS, sanitize_offset};

/// Rasterizes `glyph_id` hinted at `ppem` with fractional `offset` in px.
///
/// `offset` is in baseline-relative coordinates with x right and y up (swash's
/// convention). The returned `top` is converted to the engine's y-down
/// baseline convention. Only `Format::Alpha` masks are accepted.
pub(crate) fn rasterize_mask(
    context: &mut ScaleContext,
    font: &FontRef<'_>,
    glyph_id: u16,
    ppem: f32,
    offset: (f32, f32),
) -> Option<RasterMask> {
    let mut scaler = context.builder(*font).size(ppem).hint(true).build();
    let sources = [Source::Outline, Source::Bitmap(StrikeWith::ExactSize)];
    let mut render = Render::new(&sources);
    render.format(Format::Alpha).offset(Vector::new(
        sanitize_offset(offset.0),
        sanitize_offset(offset.1),
    ));
    let image = render.render(&mut scaler, glyph_id)?;
    if image.content != Content::Mask {
        return None;
    }
    let width = image.placement.width;
    let height = image.placement.height;
    let pixels = u64::from(width).saturating_mul(u64::from(height));
    if pixels > MAX_GLYPH_PIXELS {
        return None;
    }
    let Ok(len) = usize::try_from(pixels) else {
        return None;
    };
    if image.data.len() != len {
        return None;
    }
    let top = image.placement.top.checked_neg()?;
    Some(RasterMask {
        width,
        height,
        left: image.placement.left,
        top,
        coverage: image.data,
    })
}
