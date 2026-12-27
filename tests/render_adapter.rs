// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integration tests for the `corvnox-render` glyph source adapter.

#![cfg(feature = "render")]

use corvnox_render::GlyphSource;
use fonts::{FontEngine, FontError};

fn system_engine(px_size: f32) -> Option<FontEngine> {
    match FontEngine::system(px_size) {
        Ok(engine) => Some(engine),
        Err(FontError::NoFontsFound) => {
            eprintln!("skipping: no usable system fonts found");
            None
        }
        Err(other) => panic!("FontEngine::system({px_size}) failed unexpectedly: {other}"),
    }
}

#[test]
fn adapter_metrics_match_font_engine_metrics() {
    let Some(engine) = system_engine(16.0) else {
        return;
    };
    let font_metrics = engine.metrics();
    let source_metrics = GlyphSource::metrics(&engine);
    assert_eq!(source_metrics, engine.glyph_metrics());
    assert_eq!(source_metrics.cell_width, font_metrics.cell_width);
    assert_eq!(source_metrics.cell_height, font_metrics.cell_height);
    assert_eq!(source_metrics.ascent, font_metrics.ascent);
    assert_eq!(source_metrics.baseline, font_metrics.ascent);
}

#[test]
fn adapter_converts_raster_glyph_to_borrowed_bitmap() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let expected = engine.glyph('A').cloned().expect("'A' should resolve");
    let bitmap = GlyphSource::glyph_for(&mut engine, "A").expect("'A' should resolve");
    assert_eq!(bitmap.width, expected.width);
    assert_eq!(bitmap.height, expected.height);
    assert_eq!(bitmap.left, expected.left);
    assert_eq!(bitmap.top, expected.top);
    assert_eq!(bitmap.advance, expected.advance);
    assert_eq!(bitmap.coverage, expected.coverage.as_slice());
    assert_eq!(bitmap.coverage_at(0, 0), expected.coverage_at(0, 0));
}

#[test]
fn adapter_handles_space_clusters_controls_and_missing_glyphs() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let space = GlyphSource::glyph_for(&mut engine, " ").expect("space should resolve");
    assert!(space.is_empty());
    assert!(space.coverage.is_empty());
    assert!(space.advance > 0.0);

    assert!(GlyphSource::glyph_for(&mut engine, "\n").is_none());
    assert!(GlyphSource::glyph_for(&mut engine, "").is_none());

    let missing = GlyphSource::glyph_for(&mut engine, "\u{10FFFD}")
        .expect("missing character should synthesize a replacement");
    assert!(!missing.is_empty());
    assert!(missing.coverage.iter().any(|&coverage| coverage > 0));

    let base = GlyphSource::glyph_for(&mut engine, "e").map(|glyph| {
        (
            glyph.width,
            glyph.height,
            glyph.left,
            glyph.top,
            glyph.advance,
        )
    });
    let cluster = GlyphSource::glyph_for(&mut engine, "e\u{0301}").map(|glyph| {
        (
            glyph.width,
            glyph.height,
            glyph.left,
            glyph.top,
            glyph.advance,
        )
    });
    assert!(
        cluster.is_some(),
        "combining cluster should resolve through the chain"
    );
    assert_ne!(cluster, base, "clusters shape their full scalar sequence");
}
