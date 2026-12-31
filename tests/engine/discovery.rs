// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! System discovery and metrics tests.

use super::support::system_engine;
use fonts::FontEngine;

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
