// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Direct glyph and shaped-cluster rasterization.

use swash::scale::ScaleContext;
use swash::shape::ShapeContext;

use crate::load::LoadedFont;
use crate::raster::{RasterGlyph, compose_cluster, rasterize_id};
use crate::shape::{select_font, shape_cluster};

pub(super) fn try_single(
    ch: char,
    fonts: &[LoadedFont],
    shape_context: &mut ShapeContext,
    scale_context: &mut ScaleContext,
    ppem: f32,
) -> Option<RasterGlyph> {
    if (ch as u32) < 128 && !ch.is_control() {
        for loaded in fonts {
            let font = loaded.as_ref();
            let glyph_id = font.charmap().map(ch);
            if glyph_id != 0
                && let Some(glyph) = rasterize_id(scale_context, &font, glyph_id, ppem)
            {
                return Some(glyph);
            }
        }
        return None;
    }
    let mut buffer = [0_u8; 4];
    let cluster: &str = ch.encode_utf8(&mut buffer);
    shape_and_rasterize(cluster, fonts, shape_context, scale_context, ppem)
}

pub(super) fn shape_and_rasterize(
    cluster: &str,
    fonts: &[LoadedFont],
    shape_context: &mut ShapeContext,
    scale_context: &mut ScaleContext,
    ppem: f32,
) -> Option<RasterGlyph> {
    let index = select_font(fonts, cluster)?;
    let font = fonts.get(index)?.as_ref();
    let shaped = shape_cluster(shape_context, &font, cluster, ppem)?;
    compose_cluster(scale_context, &font, &shaped.glyphs, ppem)
}
