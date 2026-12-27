// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integration tests for deterministic metrics and raster bounds conventions.

use fonts::{FontEngine, FontError};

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

#[test]
fn metrics_are_consistent_across_sizes_and_cover_advances() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    for px in [8.0, 11.5, 16.0, 24.0] {
        engine.set_px_size(px).expect("valid size");
        let metrics = engine.metrics();
        assert_eq!(metrics.px_size, px);
        assert_eq!(
            metrics.cell_height,
            metrics
                .ascent
                .saturating_add(metrics.descent)
                .saturating_add(metrics.line_gap)
                .max(1)
        );
        assert!(metrics.cell_height >= metrics.ascent);
        assert!(metrics.ascent > 0);
        for ch in ['M', '0', 'W', ' ', 'A', 'x', 'g'] {
            if let Some(glyph) = engine.glyph(ch) {
                assert!(
                    glyph.advance <= metrics.cell_width as f32 + 0.01,
                    "cell width {} must cover {ch:?} advance {}",
                    metrics.cell_width,
                    glyph.advance
                );
            }
        }
    }
    let fresh = FontEngine::from_file(engine.primary_path(), 24.0).expect("reload");
    assert_eq!(engine.metrics(), fresh.metrics());
}

#[test]
fn raster_bounds_are_integral_and_fit_expected_conventions() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let metrics = engine.metrics();
    for ch in ['A', 'M', 'g', '@', ' ', '─'] {
        let glyph = engine.glyph(ch).expect("sample glyph").clone();
        assert_eq!(
            glyph.coverage.len(),
            (glyph.width as usize) * (glyph.height as usize)
        );
        if glyph.is_empty() {
            assert_eq!(ch, ' ');
            assert!(glyph.advance > 0.0);
            continue;
        }
        let top = i64::from(glyph.top);
        let bottom = top + i64::from(glyph.height);
        assert!(
            top >= -i64::from(metrics.ascent) - 4,
            "{ch:?} top {} above cell ascent {}",
            glyph.top,
            metrics.ascent
        );
        assert!(
            bottom <= i64::from(metrics.descent) + 4,
            "{ch:?} bottom {bottom} below cell descent {}",
            metrics.descent
        );
        assert!(glyph.advance >= 0.0 && glyph.advance.is_finite());
        assert!(glyph.coverage.iter().any(|&pixel| pixel > 0));
    }
    let a = engine.glyph('A').expect("A");
    assert!(a.top <= 0, "uppercase glyph rises above the baseline");
    let g = engine.glyph('g').expect("g");
    assert!(
        g.top + g.height as i32 > 0,
        "descender crosses below the baseline"
    );
}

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
