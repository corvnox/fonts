// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Metric consistency across sizes.

use super::support::system_engine;
use fonts::FontEngine;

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
