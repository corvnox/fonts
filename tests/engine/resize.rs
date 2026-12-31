// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Pixel-size resize tests.

use super::support::system_engine;
use fonts::{FontEngine, FontError};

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
