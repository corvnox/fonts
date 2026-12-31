// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cluster and single-character resolution pipelines.

use swash::scale::ScaleContext;
use swash::shape::ShapeContext;

use super::raster::{shape_and_rasterize, try_single};
use super::replacement::replacement_glyph;
use crate::load::LoadedFont;
use crate::metrics::FontMetrics;
use crate::raster::RasterGlyph;

pub(super) fn resolve_cluster(
    cluster: &str,
    fonts: &[LoadedFont],
    shape_context: &mut ShapeContext,
    scale_context: &mut ScaleContext,
    ppem: f32,
    metrics: FontMetrics,
) -> Option<RasterGlyph> {
    if cluster.chars().any(char::is_control) {
        return None;
    }
    if cluster.len() == 1 {
        let byte = cluster.as_bytes()[0];
        if byte < 128 {
            let ch = char::from(byte);
            return Some(resolve_single(
                ch,
                fonts,
                shape_context,
                scale_context,
                ppem,
                metrics,
            ));
        }
    }
    if let Some(glyph) = shape_and_rasterize(cluster, fonts, shape_context, scale_context, ppem) {
        return Some(glyph);
    }
    Some(replacement_glyph(
        fonts,
        shape_context,
        scale_context,
        ppem,
        metrics,
    ))
}

pub(super) fn resolve_single(
    ch: char,
    fonts: &[LoadedFont],
    shape_context: &mut ShapeContext,
    scale_context: &mut ScaleContext,
    ppem: f32,
    metrics: FontMetrics,
) -> RasterGlyph {
    try_single(ch, fonts, shape_context, scale_context, ppem)
        .unwrap_or_else(|| replacement_glyph(fonts, shape_context, scale_context, ppem, metrics))
}
