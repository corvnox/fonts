// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bitmap and synthetic-sprite size limits.

/// Maximum number of pixels in one rasterized glyph bitmap (32 MiB of coverage).
pub(crate) const MAX_GLYPH_PIXELS: u64 = 32 * 1024 * 1024;

/// Largest width or height of a synthetic replacement box, bounding its memory.
pub(crate) const MAX_REPLACEMENT_DIM: u32 = 4096;
