// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cached glyph and cluster lookup, rasterization, and replacement fallback.

use swash::scale::ScaleContext;
use swash::shape::ShapeContext;

use super::FontEngine;
use crate::load::LoadedFont;
use crate::metrics::FontMetrics;
use crate::raster::{RasterGlyph, compose_cluster, rasterize_id, replacement_box};
use crate::shape::{bounded_cluster, select_font, shape_cluster};

/// Replacement characters tried, in order, when the font chain lacks ink.
const MISSING_REPLACEMENTS: [char; 2] = ['\u{FFFD}', '?'];

impl FontEngine {
    /// Returns the rasterized glyph for `ch`, rasterizing and caching it on demand.
    ///
    /// Resolution order: primary font, then each fallback in insertion order.
    /// If no font in the chain has an outline for `ch`, the engine tries the
    /// chain's replacement character (`U+FFFD`) and then `?`; if neither yields
    /// ink, a hollow replacement box sized to one cell is synthesized. Control
    /// characters always return `None`.
    ///
    /// The returned reference borrows the engine; see [`Self::MAX_CACHED_GLYPHS`]
    /// for the cache bound.
    pub fn glyph(&mut self, ch: char) -> Option<&RasterGlyph> {
        let code = ch as u32;
        if code < 128 {
            let byte = code as u8;
            if self.cache.get_ascii(byte).is_some() {
                return self.cache.get_ascii(byte).and_then(|slot| slot);
            }
            let resolved = if ch.is_control() {
                None
            } else {
                Some(resolve_single(
                    ch,
                    &self.fonts,
                    &mut self.shape_context,
                    &mut self.scale_context,
                    self.ppem,
                    self.metrics,
                ))
            };
            return self.cache.insert_ascii(byte, resolved);
        }
        let mut buffer = [0_u8; 4];
        let cluster: &str = ch.encode_utf8(&mut buffer);
        self.lookup(cluster)
    }

    /// Returns the rasterized glyph for a grapheme `cluster`.
    ///
    /// Multi-scalar clusters (combining marks, composed sequences, emoji ZWJ
    /// sequences, keycaps, flags) are shaped as a unit and composed into one
    /// coverage bitmap with an exact integer bounding box relative to the
    /// baseline origin. Single ASCII characters use the direct-indexed fast
    /// path. Control clusters and empty input return `None`.
    ///
    /// The input is bounded to 32 scalars / 128 UTF-8 bytes. The returned
    /// reference borrows the engine and remains valid until the next cache
    /// mutation or clear.
    pub fn glyph_cluster(&mut self, cluster: &str) -> Option<&RasterGlyph> {
        let bounded = bounded_cluster(cluster);
        if bounded.is_empty() {
            return None;
        }
        self.lookup(bounded)
    }

    fn lookup(&mut self, cluster: &str) -> Option<&RasterGlyph> {
        if self.cache.get(cluster).is_some() {
            return self.cache.get(cluster).and_then(|slot| slot);
        }
        let resolved = resolve_cluster(
            cluster,
            &self.fonts,
            &mut self.shape_context,
            &mut self.scale_context,
            self.ppem,
            self.metrics,
        );
        self.cache.insert(cluster, resolved)
    }
}

fn resolve_cluster(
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

fn resolve_single(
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

fn try_single(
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

fn shape_and_rasterize(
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

fn replacement_glyph(
    fonts: &[LoadedFont],
    shape_context: &mut ShapeContext,
    scale_context: &mut ScaleContext,
    ppem: f32,
    metrics: FontMetrics,
) -> RasterGlyph {
    for alt in MISSING_REPLACEMENTS {
        if let Some(glyph) = try_single(alt, fonts, shape_context, scale_context, ppem)
            && glyph.coverage.iter().any(|&coverage| coverage > 0)
        {
            return glyph;
        }
    }
    replacement_box(metrics.cell_width, metrics.cell_height, metrics.ascent)
}
