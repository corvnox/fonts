// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integration tests for cluster shaping, composition, caching, and segmentation.

use fonts::{FontEngine, FontError, graphemes};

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

fn ink(glyph: &fonts::RasterGlyph) -> usize {
    glyph.coverage.iter().filter(|&&value| value > 0).count()
}

#[test]
fn combining_clusters_shape_the_full_sequence() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let base = engine.glyph('e').expect("'e' should resolve").clone();
    let cluster = engine
        .glyph_cluster("e\u{0301}")
        .expect("combining cluster should resolve")
        .clone();
    assert_ne!(cluster, base, "cluster must not reuse only the base glyph");
    assert_eq!(
        cluster.coverage.len(),
        (cluster.width as usize) * (cluster.height as usize)
    );
    assert!(ink(&cluster) >= ink(&base), "mark should add or keep ink");
    assert!(cluster.advance > 0.0);
    assert!(
        (cluster.advance - base.advance).abs() <= 1.0,
        "combining mark must not widen the cell advance"
    );
    assert!(
        cluster.top <= base.top,
        "acute mark should extend above the base"
    );
}

#[test]
fn multi_mark_clusters_stay_within_reasonable_bounds() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let metrics = engine.metrics();
    let base = engine.glyph('a').expect("'a' should resolve").clone();
    let cluster = engine
        .glyph_cluster("a\u{0308}\u{0301}")
        .expect("multi-mark cluster should resolve");
    assert_eq!(
        cluster.coverage.len(),
        (cluster.width as usize) * (cluster.height as usize)
    );
    assert!(cluster.width <= metrics.cell_width.saturating_mul(2));
    assert!(cluster.height <= metrics.cell_height.saturating_mul(2));
    assert!(i64::from(cluster.left) >= -i64::from(metrics.cell_width));
    assert!(cluster.left + cluster.width as i32 <= 2 * metrics.cell_width as i32);
    assert!(cluster.advance <= metrics.cell_width as f32 + 0.01);
    assert!(ink(cluster) > ink(&base));
}

#[test]
fn cluster_cache_returns_the_same_allocation_and_distinguishes_keys() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let first = engine
        .glyph_cluster("e\u{0301}")
        .expect("cluster should resolve") as *const fonts::RasterGlyph as usize;
    let second = engine
        .glyph_cluster("e\u{0301}")
        .expect("cluster should stay cached") as *const fonts::RasterGlyph
        as usize;
    assert_eq!(first, second);
    let accent = engine
        .glyph_cluster("e\u{0300}")
        .expect("grave cluster should resolve");
    assert!(ink(accent) > 0);
    assert_ne!(
        accent as *const fonts::RasterGlyph as usize, first,
        "different clusters need different cache entries"
    );
}

#[test]
fn cluster_inputs_are_bounded_and_never_panic() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    assert!(engine.glyph_cluster("").is_none());
    assert!(engine.glyph_cluster("\n").is_none());
    assert!(engine.glyph_cluster("\u{7f}").is_none());
    assert!(engine.glyph_cluster("\u{0301}").is_some());
    let long = "a".repeat(500);
    let glyph = engine.glyph_cluster(&long).expect("bounded input resolves");
    assert!(glyph.width <= engine.metrics().cell_width * 33);
    let hostile = "a\u{0301}\u{0327}\u{0308}\u{200d}\u{fe0f}".repeat(50);
    let _ = engine.glyph_cluster(&hostile);
    let replacement = engine
        .glyph_cluster("👨\u{200d}👩\u{200d}👧")
        .expect("unsupported emoji cluster resolves to replacement");
    assert!(!replacement.is_empty());
    assert!(ink(replacement) > 0);
    assert!(replacement.advance <= engine.metrics().cell_width as f32 * 2.0);
}

#[test]
fn exported_graphemes_keep_sequences_whole() {
    assert_eq!(
        graphemes("e\u{0301}x").collect::<Vec<_>>(),
        ["e\u{0301}", "x"]
    );
    assert_eq!(graphemes("🇦🇷").collect::<Vec<_>>(), ["🇦🇷"]);
    let family = "👨\u{200d}👩\u{200d}👧";
    assert_eq!(graphemes(family).collect::<Vec<_>>(), [family]);
    assert!(graphemes("").next().is_none());
}

#[test]
fn family_discovery_selects_matching_primary_font() {
    let Some(system) = system_engine(16.0) else {
        return;
    };
    let path = system.primary_path().to_path_buf();
    let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
        return;
    };
    let engine = FontEngine::from_family(stem, 16.0).expect("family should match its own file");
    assert_eq!(engine.metrics(), system.metrics());
    assert!(engine.primary_path().is_file());
    assert!(matches!(
        FontEngine::from_family("", 16.0),
        Err(FontError::NoFontsFound)
    ));
    assert!(matches!(
        FontEngine::from_family("definitely-no-such-family-xyz", 16.0),
        Err(FontError::NoFontsFound)
    ));
}
