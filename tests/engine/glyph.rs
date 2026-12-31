// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Glyph lookup and replacement tests.

use super::support::system_engine;
use fonts::RasterGlyph;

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
