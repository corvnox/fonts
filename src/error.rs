// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Typed error model for font discovery, loading, and size validation.

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

use crate::load::MAX_PX_SIZE;

/// Errors returned by [`crate::FontEngine`] constructors and fallback loading.
#[derive(Debug)]
pub enum FontError {
    /// No loadable font file was found in the standard system font directories.
    NoFontsFound,
    /// Reading a font file failed (missing path, permissions, not a regular file).
    Io {
        /// Path that could not be read.
        path: PathBuf,
        /// Underlying operating-system error.
        source: io::Error,
    },
    /// The file was read but is not a valid TTF/OTF/TTC font, or exceeds
    /// [`MAX_FONT_BYTES`](crate::MAX_FONT_BYTES).
    InvalidFont {
        /// Path of the rejected file.
        path: PathBuf,
    },
    /// The pixel size is not finite, is not greater than zero, or exceeds
    /// [`MAX_PX_SIZE`](crate::MAX_PX_SIZE).
    InvalidSize {
        /// Rejected pixel size.
        px_size: f32,
    },
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFontsFound => {
                f.write_str("no usable system fonts found in the standard font directories")
            }
            Self::Io { path, source } => {
                write!(f, "failed to read font file {}: {source}", path.display())
            }
            Self::InvalidFont { path } => {
                write!(f, "invalid or unsupported font file: {}", path.display())
            }
            Self::InvalidSize { px_size } => write!(
                f,
                "invalid font size {px_size}: expected a finite value in (0, {MAX_PX_SIZE}]"
            ),
        }
    }
}

impl Error for FontError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::NoFontsFound | Self::InvalidFont { .. } | Self::InvalidSize { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_messages_are_descriptive() {
        let io = FontError::Io {
            path: PathBuf::from("/tmp/x.ttf"),
            source: io::Error::new(io::ErrorKind::NotFound, "missing"),
        };
        assert!(io.to_string().contains("/tmp/x.ttf"));
        assert!(io.to_string().contains("missing"));
        assert!(Error::source(&io).is_some());

        let invalid = FontError::InvalidFont {
            path: PathBuf::from("/tmp/bad.ttf"),
        };
        assert!(invalid.to_string().contains("/tmp/bad.ttf"));
        assert!(Error::source(&invalid).is_none());

        assert!(
            FontError::NoFontsFound
                .to_string()
                .contains("no usable system fonts")
        );

        let size = FontError::InvalidSize { px_size: 0.0 };
        assert!(size.to_string().contains("invalid font size"));
        assert!(Error::source(&size).is_none());
    }
}
