// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Hinted swash scaling and grayscale (`Format::Alpha`) glyph rasterization.

use swash::FontRef;
use swash::scale::image::Content;
use swash::scale::{Render, ScaleContext, Source, StrikeWith};
use swash::zeno::{Format, Vector};

use super::glyph::{MAX_GLYPH_PIXELS, RasterGlyph, sanitize_advance, sanitize_offset};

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

/// Returns the scaled advance for `glyph_id`, clamped to a finite non-negative value.
fn glyph_advance(font: &FontRef<'_>, ppem: f32, glyph_id: u16) -> f32 {
    let advance = font.glyph_metrics(&[]).scale(ppem).advance_width(glyph_id);
    sanitize_advance(advance)
}

/// Rasterizes an already resolved glyph id at the baseline origin.
pub(crate) fn rasterize_id(
    context: &mut ScaleContext,
    font: &FontRef<'_>,
    glyph_id: u16,
    ppem: f32,
) -> Option<RasterGlyph> {
    let advance = glyph_advance(font, ppem, glyph_id);
    let mask = rasterize_mask(context, font, glyph_id, ppem, (0.0, 0.0))?;
    Some(mask.into_glyph(advance))
}
