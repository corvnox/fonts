// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Shaping of one cluster string into positioned glyphs via swash.

use swash::FontRef;
use swash::shape::ShapeContext;

use super::fallback::{cluster_direction, cluster_script};
use crate::raster::{ShapedGlyph, sanitize_advance, sanitize_offset};

/// Upper bound on glyphs kept from one shaped cluster.
const MAX_SHAPED_GLYPHS: usize = 64;

/// Result of shaping one cluster.
pub(crate) struct ShapedCluster {
    pub(crate) glyphs: Vec<ShapedGlyph>,
}

/// Shapes `cluster` with `font` at `ppem`, returning positioned glyphs.
pub(crate) fn shape_cluster(
    context: &mut ShapeContext,
    font: &FontRef<'_>,
    cluster: &str,
    ppem: f32,
) -> Option<ShapedCluster> {
    let mut shaper = context
        .builder(*font)
        .script(cluster_script(cluster))
        .direction(cluster_direction(cluster))
        .size(ppem)
        .build();
    shaper.add_str(cluster);
    let mut glyphs = Vec::new();
    let mut overflow = false;
    shaper.shape_with(|glyph_cluster| {
        for glyph in glyph_cluster.glyphs {
            if glyphs.len() >= MAX_SHAPED_GLYPHS {
                overflow = true;
                continue;
            }
            glyphs.push(ShapedGlyph {
                glyph_id: glyph.id,
                x: sanitize_offset(glyph.x),
                y: sanitize_offset(glyph.y),
                advance: sanitize_advance(glyph.advance),
                is_mark: glyph.info.is_mark(),
            });
        }
    });
    if overflow || glyphs.is_empty() || glyphs.iter().any(|glyph| glyph.glyph_id == 0) {
        return None;
    }
    Some(ShapedCluster { glyphs })
}
