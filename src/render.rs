// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Adapter from [`FontEngine`] to the `corvnox-render` glyph contract.
//!
//! Dependency direction is `fonts -> corvnox-render`: the renderer stays
//! `no_std` and never depends on this crate. The adapter is compiled under the
//! default `render` feature; disabling default features leaves `ab_glyph` as
//! the only dependency and omits these impls.

use corvnox_render::{GlyphBitmap, GlyphMetrics, GlyphSource};

use crate::FontEngine;

impl FontEngine {
    /// Returns the grid metrics in the form expected by `corvnox-render`.
    ///
    /// The cell dimensions and ascent come from [`FontEngine::metrics`], and
    /// the baseline is placed at `ascent`, matching the coordinate convention
    /// of [`glyph_for`](GlyphSource::glyph_for).
    #[must_use]
    pub fn glyph_metrics(&self) -> GlyphMetrics {
        let metrics = self.metrics();
        GlyphMetrics::new(metrics.cell_width, metrics.cell_height, metrics.ascent)
    }
}

impl GlyphSource for FontEngine {
    fn metrics(&self) -> GlyphMetrics {
        self.glyph_metrics()
    }

    /// Returns a borrowed coverage bitmap for `cluster` without copying.
    ///
    /// Multi-scalar clusters use their first scalar as the base character.
    /// Missing glyphs follow [`FontEngine::glyph`] exactly: the primary and
    /// fallback chain is searched, then `U+FFFD` and `?`, then a synthesized
    /// hollow box sized to one cell. Control characters and empty clusters
    /// return `None`, which tells the renderer to use its built-in fallback.
    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        let ch = cluster.chars().next()?;
        let glyph = FontEngine::glyph(self, ch)?;
        Some(GlyphBitmap::new(
            glyph.width,
            glyph.height,
            glyph.left,
            glyph.top,
            glyph.advance,
            &glyph.coverage,
        ))
    }
}
