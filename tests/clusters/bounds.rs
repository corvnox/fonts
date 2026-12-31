// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cluster input bounding tests.

use super::support::{ink, system_engine};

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
