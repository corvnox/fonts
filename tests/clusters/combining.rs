// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Combining-mark cluster shaping tests.

use super::support::{ink, system_engine};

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
