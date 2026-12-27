// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Pixel-size validation and bounded font-file loading into owned font bytes.

use std::fs;
use std::io;
use std::path::Path;

use swash::{CacheKey, FontRef};

use crate::error::FontError;

/// Largest pixel size accepted by [`crate::FontEngine`] constructors.
pub const MAX_PX_SIZE: f32 = 4096.0;

/// Largest font file, in bytes, that will be read from disk.
pub const MAX_FONT_BYTES: u64 = 64 * 1024 * 1024;

/// Rejects non-finite, non-positive, and oversized pixel sizes.
pub(crate) fn validate_size(px_size: f32) -> Result<(), FontError> {
    if px_size.is_finite() && px_size > 0.0 && px_size <= MAX_PX_SIZE {
        Ok(())
    } else {
        Err(FontError::InvalidSize { px_size })
    }
}

/// An owned, validated font file face 0.
///
/// The bytes stay resident so `FontRef` views can be materialized cheaply
/// without re-reading or re-validating the file. The cache key is captured at
/// load time so swash's internal caches keep hitting across lookups.
#[derive(Clone)]
pub(crate) struct LoadedFont {
    data: Vec<u8>,
    offset: u32,
    key: CacheKey,
}

impl LoadedFont {
    /// Returns a borrowed swash view of the loaded face.
    pub(crate) fn as_ref(&self) -> FontRef<'_> {
        FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        }
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_sizes_are_accepted() {
        assert!(validate_size(1.0).is_ok());
        assert!(validate_size(16.0).is_ok());
        assert!(validate_size(MAX_PX_SIZE).is_ok());
    }

    #[test]
    fn invalid_sizes_are_rejected() {
        for px_size in [
            0.0,
            -1.0,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            MAX_PX_SIZE * 2.0,
        ] {
            let err = validate_size(px_size).expect_err("size should be rejected");
            match err {
                FontError::InvalidSize { px_size: reported } => {
                    assert_eq!(reported.to_bits(), px_size.to_bits());
                }
                other => panic!("expected InvalidSize, got {other:?}"),
            }
        }
    }
}
