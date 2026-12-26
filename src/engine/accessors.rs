// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Read-only accessors and `Debug` output for [`FontEngine`].

use std::fmt;
use std::path::Path;

use super::FontEngine;
use crate::metrics::FontMetrics;

impl FontEngine {
    /// Returns the integer cell metrics computed from the primary font.
    pub fn metrics(&self) -> FontMetrics {
        self.metrics
    }

    /// Returns the pixel size currently used for metrics and rasterization.
    pub fn px_size(&self) -> f32 {
        self.px_size
    }

    /// Returns the fixed cell width in pixels (`metrics().cell_width`).
    pub fn cell_width(&self) -> u32 {
        self.metrics.cell_width
    }

    /// Returns the fixed cell height in pixels (`metrics().cell_height`).
    pub fn cell_height(&self) -> u32 {
        self.metrics.cell_height
    }

    /// Returns the path of the primary font file.
    pub fn primary_path(&self) -> &Path {
        &self.primary_path
    }

    /// Returns the number of loaded fallback fonts (excluding the primary).
    pub fn fallback_count(&self) -> usize {
        self.fonts.len().saturating_sub(1)
    }

    /// Returns the number of characters currently held in the glyph cache.
    pub fn cached_glyph_count(&self) -> usize {
        self.cache.glyph_count()
    }
}

impl fmt::Debug for FontEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FontEngine")
            .field("primary_path", &self.primary_path)
            .field("font_count", &self.fonts.len())
            .field("px_size", &self.px_size)
            .field("metrics", &self.metrics)
            .field("cached_glyphs", &self.cache.glyph_count())
            .finish()
    }
}
