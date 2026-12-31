// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! File checks and bounded reads for font loading.

use std::fs;
use std::io;
use std::path::Path;

use swash::FontRef;

use super::limits::MAX_FONT_BYTES;
use super::loaded::LoadedFont;
use crate::error::FontError;

/// Reads `path` and validates face 0 as a TTF, OTF, or TTC font.
///
/// The file is stat-ed first so oversized files are never read into memory and
/// non-regular files (directories, sockets) are rejected as [`FontError::Io`].
pub(crate) fn load_font(path: &Path) -> Result<LoadedFont, FontError> {
    let metadata = fs::metadata(path).map_err(|source| FontError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if !metadata.is_file() {
        let source = io::Error::new(io::ErrorKind::InvalidInput, "not a regular file");
        return Err(FontError::Io {
            path: path.to_path_buf(),
            source,
        });
    }
    if metadata.len() > MAX_FONT_BYTES {
        return Err(FontError::InvalidFont {
            path: path.to_path_buf(),
        });
    }
    let data = fs::read(path).map_err(|source| FontError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if data.len() as u64 > MAX_FONT_BYTES {
        return Err(FontError::InvalidFont {
            path: path.to_path_buf(),
        });
    }
    let (offset, key) = {
        let font = FontRef::from_index(&data, 0).ok_or_else(|| FontError::InvalidFont {
            path: path.to_path_buf(),
        })?;
        (font.offset, font.key)
    };
    Ok(LoadedFont { data, offset, key })
}
