// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cluster cache identity tests.

use super::support::{ink, system_engine};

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
