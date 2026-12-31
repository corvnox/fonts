// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Resize determinism and bounded cache behavior.

use super::support::system_engine;
use fonts::FontEngine;

#[test]
fn resizing_is_deterministic_and_cache_counts_stay_bounded() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let first = engine.glyph('A').expect("A").clone();
    let cluster = engine.glyph_cluster("e\u{0301}").expect("cluster").clone();
    engine.set_px_size(16.0).expect("same size");
    assert_eq!(engine.cached_glyph_count(), 0);
    assert_eq!(engine.glyph('A'), Some(&first));
    assert_eq!(engine.glyph_cluster("e\u{0301}"), Some(&cluster));
    assert!(engine.cached_glyph_count() <= FontEngine::MAX_CACHED_GLYPHS);
}
