// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integration tests for discovery, metrics, rasterization, and caching.
//!
//! Tests that need a real font call `FontEngine::system` and skip cleanly when
//! no usable system font exists, so the suite does not hard-require a specific
//! font family.

use fonts::{FontEngine, FontError, FontMetrics, RasterGlyph};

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

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn public_types_are_send_and_sync() {
    assert_send_sync::<FontEngine>();
    assert_send_sync::<FontError>();
    assert_send_sync::<FontMetrics>();
    assert_send_sync::<RasterGlyph>();
}

#[test]
fn system_metrics_are_positive_and_consistent() {
    let Some(engine) = system_engine(16.0) else {
        return;
    };
    let metrics = engine.metrics();
    assert_eq!(engine.px_size(), 16.0);
    assert_eq!(metrics.px_size, 16.0);
    assert!(metrics.cell_width > 0, "cell width must be positive");
    assert!(metrics.cell_height > 0, "cell height must be positive");
    assert!(metrics.ascent > 0, "ascent must be positive");
    let expected_height = metrics
        .ascent
        .saturating_add(metrics.descent)
        .saturating_add(metrics.line_gap)
        .max(1);
    assert_eq!(metrics.cell_height, expected_height);
    assert_eq!(engine.cell_width(), metrics.cell_width);
    assert_eq!(engine.cell_height(), metrics.cell_height);
    assert!(engine.primary_path().is_file());
    assert!(engine.fallback_count() <= 8);
}

#[test]
fn system_discovery_is_deterministic() {
    let Some(first) = system_engine(15.5) else {
        return;
    };
    let second = FontEngine::system(15.5).expect("second discovery should succeed");
    assert_eq!(first.primary_path(), second.primary_path());
    assert_eq!(first.metrics(), second.metrics());
    assert_eq!(first.fallback_count(), second.fallback_count());
}

#[test]
fn glyph_a_is_rasterized_and_cached() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let first_pointer = {
        let glyph = engine.glyph('A').expect("'A' should resolve");
        assert!(
            glyph.width > 0 && glyph.height > 0,
            "'A' should have a bitmap"
        );
        assert_eq!(
            glyph.coverage.len(),
            (glyph.width as usize) * (glyph.height as usize)
        );
        assert!(
            glyph.coverage.iter().any(|&coverage| coverage > 0),
            "'A' should have ink"
        );
        assert!(glyph.advance > 0.0, "'A' should advance the pen");
        assert_eq!(glyph.coverage_at(glyph.width, 0), 0);
        assert_eq!(glyph.coverage_at(0, glyph.height), 0);
        glyph as *const RasterGlyph as usize
    };
    assert_eq!(engine.cached_glyph_count(), 1);

    let second = engine.glyph('A').expect("'A' should stay cached");
    assert_eq!(
        second as *const RasterGlyph as usize, first_pointer,
        "second lookup must return the cached glyph"
    );
    assert_eq!(engine.cached_glyph_count(), 1);
}

#[test]
fn space_is_blank_with_positive_advance_and_controls_are_none() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let space = engine.glyph(' ').expect("space should be mapped");
    assert!(space.is_empty(), "space has no outline");
    assert!(space.coverage.is_empty());
    assert!(space.advance > 0.0, "space must advance the pen");
    assert!(engine.glyph('\n').is_none());
    assert!(engine.glyph('\0').is_none());
    assert!(engine.glyph('\u{7f}').is_none());
}

#[test]
fn unsupported_char_falls_back_to_rendered_replacement() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let replacement = engine
        .glyph('\u{10FFFD}')
        .expect("an unsupported character should still render a replacement");
    assert!(!replacement.is_empty(), "replacement must have a bitmap");
    assert_eq!(
        replacement.coverage.len(),
        (replacement.width as usize) * (replacement.height as usize)
    );
    assert!(
        replacement.coverage.iter().any(|&coverage| coverage > 0),
        "replacement must have ink"
    );
}

#[test]
fn from_file_matches_discovered_system_font() {
    let Some(system) = system_engine(16.0) else {
        return;
    };
    let path = system.primary_path().to_path_buf();
    let mut engine = FontEngine::from_file(&path, 16.0).expect("discovered font should load");
    assert_eq!(engine.primary_path(), path.as_path());
    assert_eq!(engine.metrics(), system.metrics());
    assert_eq!(engine.fallback_count(), system.fallback_count());
    let glyph = engine.glyph('A').expect("'A' should resolve");
    assert!(glyph.coverage.iter().any(|&coverage| coverage > 0));
}

#[test]
fn set_px_size_recomputes_metrics_and_rerasterizes_glyphs() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let path = engine.primary_path().to_path_buf();
    let original_metrics = engine.metrics();
    let original_glyph = engine.glyph('A').expect("'A' at 16 px").clone();
    assert_eq!(engine.cached_glyph_count(), 1);

    engine.set_px_size(24.0).expect("24 px is valid");
    assert_eq!(engine.px_size(), 24.0);
    assert_eq!(engine.metrics().px_size, 24.0);
    assert_eq!(
        engine.cached_glyph_count(),
        0,
        "resize invalidates the cache"
    );

    let mut fresh = FontEngine::from_file(&path, 24.0).expect("fresh engine at 24 px");
    assert_eq!(engine.metrics(), fresh.metrics());
    assert_eq!(engine.primary_path(), path.as_path());
    assert_eq!(engine.fallback_count(), fresh.fallback_count());
    let resized_glyph = engine.glyph('A').expect("'A' at 24 px");
    let expected_glyph = fresh.glyph('A').expect("'A' at 24 px in fresh engine");
    assert_eq!(resized_glyph, expected_glyph);
    assert_eq!(engine.cached_glyph_count(), 1);
    assert_ne!(original_metrics, engine.metrics());
    assert_ne!(original_glyph.width, 0);
}

#[test]
fn set_px_size_rejects_invalid_sizes_without_mutating_state() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let metrics = engine.metrics();
    let px_size = engine.px_size();
    let glyph = engine.glyph('A').expect("'A' should resolve").clone();
    assert_eq!(engine.cached_glyph_count(), 1);

    for invalid in [
        0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        fonts::MAX_PX_SIZE * 2.0,
    ] {
        let error = engine
            .set_px_size(invalid)
            .expect_err("invalid size must be rejected");
        assert!(matches!(error, FontError::InvalidSize { .. }));
        assert_eq!(engine.px_size().to_bits(), px_size.to_bits());
        assert_eq!(engine.metrics(), metrics);
        assert_eq!(engine.cached_glyph_count(), 1);
        assert_eq!(engine.glyph('A'), Some(&glyph));
    }
}

#[test]
fn with_px_size_clears_all_cache_tables_and_preserves_fallbacks() {
    let Some(base) = system_engine(16.0) else {
        return;
    };
    let path = base.primary_path().to_path_buf();
    let mut engine = FontEngine::with_fallback(&path, [&path], 16.0).expect("primary loads");
    assert_eq!(engine.fallback_count(), 1);
    let _ = engine.glyph('A').expect("ASCII glyph");
    let _ = engine.glyph('Ω').expect("non-ASCII glyph");
    let _ = engine.glyph('\n');
    assert_eq!(engine.cached_glyph_count(), 3);

    let mut resized = engine.with_px_size(20.0).expect("20 px is valid");
    assert_eq!(resized.px_size(), 20.0);
    assert_eq!(resized.fallback_count(), 1);
    assert_eq!(resized.primary_path(), path.as_path());
    assert_eq!(resized.cached_glyph_count(), 0);

    let fresh = FontEngine::from_file(&path, 20.0).expect("fresh engine at 20 px");
    assert_eq!(resized.metrics(), fresh.metrics());
    assert!(resized.glyph('A').is_some());
    assert!(resized.glyph('Ω').is_some());
    assert!(resized.glyph('\n').is_none());
    let missing = resized
        .glyph('\u{10FFFD}')
        .expect("missing characters still synthesize a replacement");
    assert!(!missing.is_empty());
    assert!(missing.coverage.iter().any(|&coverage| coverage > 0));
}

#[test]
fn glyph_cache_is_bounded() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let total = FontEngine::MAX_CACHED_GLYPHS + 33;
    for offset in 0..total {
        let code = 0xE000_u32 + offset as u32;
        let ch = char::from_u32(code).expect("BMP private-use scalar is valid");
        let _ = engine.glyph(ch);
    }
    assert!(engine.cached_glyph_count() <= FontEngine::MAX_CACHED_GLYPHS);
    assert!(engine.cached_glyph_count() > 0);
}
