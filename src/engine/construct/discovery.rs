// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Primary font selection from system directories and families.

use super::auto::auto_fallbacks;
use super::limits::MAX_LOAD_ATTEMPTS;
use crate::discovery::{family_candidates, system_font_candidates, system_ui_candidates};
use crate::engine::FontEngine;
use crate::error::FontError;
use crate::load::{load_font, validate_size};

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
                let fallbacks = auto_fallbacks(&path);
                return Ok(Self::assemble(path, font, fallbacks, px_size));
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
                let fallbacks = auto_fallbacks(&path);
                return Ok(Self::assemble(path, font, fallbacks, px_size));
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
                let fallbacks = auto_fallbacks(&path);
                return Ok(Self::assemble(path, font, fallbacks, px_size));
            }
        }
        Err(FontError::NoFontsFound)
    }
}
