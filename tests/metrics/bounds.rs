// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Raster bounds and coordinate conventions.

use super::support::system_engine;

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
