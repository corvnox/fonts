// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Hard size limits for pixel sizes and font files.

/// Largest pixel size accepted by [`crate::FontEngine`] constructors.
pub const MAX_PX_SIZE: f32 = 4096.0;

/// Largest font file, in bytes, that will be read from disk.
pub const MAX_FONT_BYTES: u64 = 64 * 1024 * 1024;
