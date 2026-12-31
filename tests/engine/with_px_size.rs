// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Consuming resize behavior tests.

use super::support::system_engine;
use fonts::FontEngine;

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
