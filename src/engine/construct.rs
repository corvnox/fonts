// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Font engine construction, resizing, fallback loading, and family selection.

use std::path::Path;

use super::FontEngine;
use crate::discovery::{family_candidates, system_font_candidates, system_ui_candidates};
use crate::error::FontError;
use crate::load::{load_font, validate_size};

/// Maximum number of ranked system candidates tried by discovery constructors.
const MAX_LOAD_ATTEMPTS: usize = 64;
/// Maximum fallback fonts accepted by [`Self::with_fallback`].
const MAX_FALLBACKS: usize = 64;

impl FontEngine {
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

    /// Loads the first system font matching `family` at `px_size`.
    ///
    /// Matching is case-insensitive and ignores spaces, hyphens and
    /// underscores; it checks filenames and, for a bounded number of remaining
    /// candidates, embedded Family/TypographicFamily/Full names. At most 64
    /// matched candidates are tried.
    ///
    /// # Errors
    ///
    /// Returns [`FontError::InvalidSize`] for an invalid `px_size`, or
    /// [`FontError::NoFontsFound`] when no matching font can be loaded.
    pub fn from_family(family: &str, px_size: f32) -> Result<Self, FontError> {
        validate_size(px_size)?;
        for path in family_candidates(family)
            .into_iter()
            .take(MAX_LOAD_ATTEMPTS)
        {
            if let Ok(font) = load_font(&path) {
                return Ok(Self::assemble(path, font, Vec::new(), px_size));
            }
        }
        Err(FontError::NoFontsFound)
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
    /// fallback cannot prevent the engine from starting. At most 64 fallbacks
    /// are loaded.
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
        for path in fallbacks.into_iter().take(MAX_FALLBACKS) {
            if let Ok(fallback) = load_font(path.as_ref()) {
                extra.push(fallback);
            }
        }
        Ok(Self::assemble(primary.to_path_buf(), font, extra, px_size))
    }
}
