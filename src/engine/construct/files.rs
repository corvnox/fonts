// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Explicit file and fallback-chain construction.

use std::path::Path;

use super::auto::auto_fallbacks;
use super::limits::MAX_FALLBACKS;
use crate::engine::FontEngine;
use crate::error::FontError;
use crate::load::{load_font, validate_size};

impl FontEngine {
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
        let fallbacks = auto_fallbacks(path);
        Ok(Self::assemble(path.to_path_buf(), font, fallbacks, px_size))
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
