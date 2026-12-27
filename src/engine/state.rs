// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Font engine state: parsed font chain, metrics, caches, and swash contexts.

use std::path::PathBuf;

use swash::scale::ScaleContext;
use swash::shape::ShapeContext;

use crate::cache::GlyphCache;
use crate::load::LoadedFont;
use crate::metrics::FontMetrics;

/// A system monospace font engine with integer cell metrics and a glyph cache.
///
/// The engine owns loaded primary and fallback font bytes. Cell geometry is
/// derived from the primary font at the current pixel size; resizing reuses the
/// loaded bytes without re-reading or re-parsing files. Glyphs and clusters
/// are shaped and rasterized lazily on first use and cached by cluster.
///
/// Caches are bounded: [`Self::MAX_CACHED_GLYPHS`] cached clusters, at most 32
/// scalars / 128 bytes per shaped cluster, a 64-entry scaling context and a
/// 16-entry shaping context.
pub struct FontEngine {
    pub(super) primary_path: PathBuf,
    pub(super) fonts: Vec<LoadedFont>,
    pub(super) px_size: f32,
    pub(super) ppem: f32,
    pub(super) metrics: FontMetrics,
    pub(super) cache: GlyphCache,
    pub(super) shape_context: ShapeContext,
    pub(super) scale_context: ScaleContext,
}

impl FontEngine {
    /// Maximum number of clusters held in the glyph cache.
    ///
    /// When the cache is full it is cleared before the next glyph is inserted,
    /// bounding memory to roughly this many rasterized glyphs.
    pub const MAX_CACHED_GLYPHS: usize = GlyphCache::MAX_GLYPHS;
}
