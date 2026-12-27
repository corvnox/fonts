// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for coverage accessors and the synthetic replacement box.

use super::glyph::MAX_REPLACEMENT_DIM;
use super::{RasterGlyph, replacement_box};

#[test]
fn coverage_accessors_are_bounds_checked() {
    let glyph = RasterGlyph {
        width: 2,
        height: 2,
        left: 0,
        top: 0,
        advance: 2.0,
        coverage: vec![0, 1, 2, 3],
    };
    assert!(!glyph.is_empty());
    assert_eq!(glyph.coverage_at(0, 0), 0);
    assert_eq!(glyph.coverage_at(1, 0), 1);
    assert_eq!(glyph.coverage_at(0, 1), 2);
    assert_eq!(glyph.coverage_at(1, 1), 3);
    assert_eq!(glyph.coverage_at(2, 0), 0);
    assert_eq!(glyph.coverage_at(0, 9), 0);
}

#[test]
fn replacement_box_draws_a_hollow_cell_border() {
    let glyph = replacement_box(8, 16, 12);
    assert_eq!((glyph.width, glyph.height), (8, 16));
    assert_eq!((glyph.left, glyph.top), (0, -12));
    assert_eq!(glyph.advance, 8.0);
    assert_eq!(glyph.coverage.len(), 8 * 16);
    assert_eq!(glyph.coverage_at(0, 0), 255);
    assert_eq!(glyph.coverage_at(7, 0), 255);
    assert_eq!(glyph.coverage_at(0, 15), 255);
    assert_eq!(glyph.coverage_at(7, 15), 255);
    assert_eq!(glyph.coverage_at(4, 8), 0);
}

#[test]
fn replacement_box_survives_degenerate_cells() {
    let glyph = replacement_box(0, 0, 0);
    assert_eq!((glyph.width, glyph.height), (1, 1));
    assert_eq!(glyph.coverage_at(0, 0), 255);
    let huge = replacement_box(u32::MAX, u32::MAX, u32::MAX);
    assert_eq!(
        (huge.width, huge.height),
        (MAX_REPLACEMENT_DIM, MAX_REPLACEMENT_DIM)
    );
}
