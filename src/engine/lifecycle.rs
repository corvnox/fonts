// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Engine resizing, fallback loading, and assembled state construction.

use std::path::Path;

use swash::scale::ScaleContext;
use swash::shape::ShapeContext;

use super::FontEngine;
use crate::cache::GlyphCache;
use crate::error::FontError;
use crate::load::{LoadedFont, load_font, validate_size};
use crate::metrics::{compute_metrics, effective_ppem};

/// Bounded swash shaping and scaling context cache entries.
const SHAPE_CACHE_ENTRIES: usize = 16;
const SCALE_CACHE_ENTRIES: usize = 64;

impl FontEngine {
    /// Changes the pixel size, recomputing cell metrics and clearing the cache.
    ///
    /// The already parsed primary and fallback fonts are reused, so resizing
    /// does not read or re-parse font files. Glyphs cached at the previous size
    /// are discarded; the next lookup rasterizes at `px_size`.
    ///
    /// On error the engine is left unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] for a non-finite, non-positive, or
    /// oversized `px_size`.
    pub fn set_px_size(&mut self, px_size: f32) -> Result<(), FontError> {
        validate_size(px_size)?;
        let ppem = effective_ppem(&self.fonts[0].as_ref(), px_size);
        let metrics = compute_metrics(&self.fonts[0].as_ref(), px_size, ppem);
        self.px_size = px_size;
        self.ppem = ppem;
        self.metrics = metrics;
        self.cache.clear();
        Ok(())
    }

    /// Consumes the engine and returns it resized to `px_size`.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] for an invalid `px_size`.
    pub fn with_px_size(mut self, px_size: f32) -> Result<Self, FontError> {
        self.set_px_size(px_size)?;
        Ok(self)
    }

    /// Loads `path` and appends it to the end of the fallback chain.
    ///
    /// The glyph cache is cleared so characters that previously resolved to a
    /// replacement glyph can pick up the new fallback.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::Io`] or [`FontError::InvalidFont`] if `path` cannot
    /// be loaded; the engine is left unchanged in that case.
    pub fn add_fallback_file(&mut self, path: &Path) -> Result<(), FontError> {
        let font = load_font(path)?;
        self.fonts.push(font);
        self.cache.clear();
        Ok(())
    }

    pub(super) fn assemble(
        primary_path: std::path::PathBuf,
        primary: LoadedFont,
        fallbacks: Vec<LoadedFont>,
        px_size: f32,
    ) -> Self {
        let ppem = effective_ppem(&primary.as_ref(), px_size);
        let metrics = compute_metrics(&primary.as_ref(), px_size, ppem);
        let mut fonts = Vec::with_capacity(1 + fallbacks.len());
        fonts.push(primary);
        fonts.extend(fallbacks);
        Self {
            primary_path,
            fonts,
            px_size,
            ppem,
            metrics,
            cache: GlyphCache::default(),
            shape_context: ShapeContext::with_max_entries(SHAPE_CACHE_ENTRIES),
            scale_context: ScaleContext::with_max_entries(SCALE_CACHE_ENTRIES),
        }
    }
}
