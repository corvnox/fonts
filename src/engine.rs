// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! The public font engine: construction, font chain ownership, and glyph lookup.

mod accessors;

use std::path::{Path, PathBuf};

use ab_glyph::FontArc;

use crate::cache::GlyphCache;
use crate::discovery::{system_font_candidates, system_ui_candidates};
use crate::error::FontError;
use crate::load::{load_font, validate_size};
use crate::metrics::{FontMetrics, compute_metrics};
use crate::raster::RasterGlyph;

/// Maximum number of ranked system candidates tried by [`FontEngine::system`].
const MAX_LOAD_ATTEMPTS: usize = 64;

/// A system monospace font engine with integer cell metrics and a glyph cache.
///
/// The engine owns a parsed primary font plus an optional ordered list of
/// fallback fonts. Cell geometry is derived from the parsed primary font at the
/// current pixel size; [`Self::set_px_size`] and [`Self::with_px_size`] resize
/// the engine without re-reading or re-parsing font files. Glyphs are
/// rasterized lazily on first use and cached by character.
pub struct FontEngine {
    primary_path: PathBuf,
    fonts: Vec<FontArc>,
    px_size: f32,
    metrics: FontMetrics,
    cache: GlyphCache,
}

impl FontEngine {
    /// Maximum number of characters held in the glyph cache.
    ///
    /// When the cache is full it is cleared before the next glyph is inserted,
    /// bounding memory to roughly this many rasterized glyphs.
    pub const MAX_CACHED_GLYPHS: usize = GlyphCache::MAX_GLYPHS;

    /// Discovers a system monospace font and loads the best candidate at `px_size`.
    ///
    /// The standard directories `/usr/share/fonts`, `/usr/local/share/fonts`,
    /// `$HOME/.local/share/fonts`, and `$HOME/.fonts` (when `HOME` is set) are
    /// scanned recursively, bounded in depth and entry count. Candidates are
    /// ranked so preferred monospace filenames (DejaVuSansMono, LiberationMono,
    /// NotoSansMono, JetBrainsMono, FiraCode, Hack, UbuntuMono, SourceCodePro,
    /// Inconsolata, CascadiaMono, Courier) and regular faces are tried first,
    /// with any other loadable font as a last resort. At most 64 ranked
    /// candidates are read.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] for a non-finite, non-positive, or
    /// oversized `px_size`, or [`FontError::NoFontsFound`] when no candidate
    /// could be loaded.
    pub fn system(px_size: f32) -> Result<Self, FontError> {
        validate_size(px_size)?;
        for path in system_font_candidates().into_iter().take(MAX_LOAD_ATTEMPTS) {
            if let Ok(font) = load_font(&path) {
                return Ok(Self::assemble(path, font, Vec::new(), px_size));
            }
        }
        Err(FontError::NoFontsFound)
    }

    /// Discovers a system proportional sans-serif UI font and loads the best
    /// candidate at `px_size` for window chrome (titlebar, tabs, menus, panels).
    ///
    /// Preferred UI families such as Inter, SF Pro, Roboto Sans, Noto Sans
    /// Regular, Cantarell, Adwaita Sans, Liberation Sans and DejaVu Sans are
    /// ranked before remaining fonts. Falls back to [`Self::system`] families
    /// only if no usable candidate loads.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] or [`FontError::NoFontsFound`].
    pub fn system_ui(px_size: f32) -> Result<Self, FontError> {
        validate_size(px_size)?;
        for path in system_ui_candidates().into_iter().take(MAX_LOAD_ATTEMPTS) {
            if let Ok(font) = load_font(&path) {
                return Ok(Self::assemble(path, font, Vec::new(), px_size));
            }
        }
        Self::system(px_size)
    }

    /// Loads exactly `path` as the primary font at `px_size`.
    ///
    /// `path` may be a TTF, OTF, or TTC file; for collections, face 0 is used.
    /// The pixel size is validated before the file is touched.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] for an invalid `px_size`,
    /// [`FontError::Io`] when the file cannot be read, or
    /// [`FontError::InvalidFont`] when it is not a usable font.
    pub fn from_file(path: &Path, px_size: f32) -> Result<Self, FontError> {
        validate_size(px_size)?;
        let font = load_font(path)?;
        Ok(Self::assemble(
            path.to_path_buf(),
            font,
            Vec::new(),
            px_size,
        ))
    }

    /// Loads `primary` plus an ordered list of fallback fonts at `px_size`.
    ///
    /// Errors from the primary font are returned. Fallback entries are
    /// best-effort: files that cannot be read or parsed are skipped so a broken
    /// fallback cannot prevent the engine from starting.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] for an invalid `px_size`, or the
    /// primary font's [`FontError::Io`] / [`FontError::InvalidFont`].
    pub fn with_fallback<I, P>(
        primary: &Path,
        fallbacks: I,
        px_size: f32,
    ) -> Result<Self, FontError>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        validate_size(px_size)?;
        let font = load_font(primary)?;
        let mut extra = Vec::new();
        for path in fallbacks {
            if let Ok(fallback) = load_font(path.as_ref()) {
                extra.push(fallback);
            }
        }
        Ok(Self::assemble(primary.to_path_buf(), font, extra, px_size))
    }

    /// Changes the pixel size, recomputing cell metrics and clearing the cache.
    ///
    /// The already parsed primary and fallback fonts are reused, so resizing
    /// does not read or re-parse font files. Glyphs cached at the previous size
    /// are discarded; the next [`Self::glyph`] lookup rasterizes at `px_size`.
    ///
    /// On error the engine is left unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] for a non-finite, non-positive, or
    /// oversized `px_size`.
    pub fn set_px_size(&mut self, px_size: f32) -> Result<(), FontError> {
        validate_size(px_size)?;
        let metrics = compute_metrics(&self.fonts[0], px_size);
        self.px_size = px_size;
        self.metrics = metrics;
        self.cache.clear();
        Ok(())
    }

    /// Consumes the engine and returns it resized to `px_size`.
    ///
    /// This is a convenience wrapper around [`Self::set_px_size`]; the font
    /// files are neither re-read nor re-parsed.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] for a non-finite, non-positive, or
    /// oversized `px_size`.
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

    /// Returns the rasterized glyph for `ch`, rasterizing and caching it on demand.
    ///
    /// Resolution order: primary font, then each fallback in insertion order.
    /// If no font in the chain has an outline for `ch`, the engine tries the
    /// chain's replacement character (`U+FFFD`) and then `?`; if neither yields
    /// ink, a hollow replacement box sized to one cell is synthesized. Control
    /// characters always return `None`.
    ///
    /// The returned reference borrows the engine; see [`Self::MAX_CACHED_GLYPHS`]
    /// for the cache bound.
    pub fn glyph(&mut self, ch: char) -> Option<&RasterGlyph> {
        self.cache.get(ch, &self.fonts, self.metrics, self.px_size)
    }

    fn assemble(
        primary_path: PathBuf,
        primary: FontArc,
        fallbacks: Vec<FontArc>,
        px_size: f32,
    ) -> Self {
        let metrics = compute_metrics(&primary, px_size);
        let mut fonts = Vec::with_capacity(1 + fallbacks.len());
        fonts.push(primary);
        fonts.extend(fallbacks);
        Self {
            primary_path,
            fonts,
            px_size,
            metrics,
            cache: GlyphCache::default(),
        }
    }
}
