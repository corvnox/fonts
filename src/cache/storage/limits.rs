// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cache table size limits.

/// Number of single-byte ASCII slots with direct indexing (no hashing).
pub(in crate::cache) const ASCII_SLOTS: usize = 128;

/// Maximum number of clusters cached before the cache is cleared.
pub(in crate::cache) const MAX_GLYPHS: usize = 4096;
