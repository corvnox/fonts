// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounds for candidate attempts and automatic fallbacks.

/// Maximum number of ranked system candidates tried by discovery constructors.
pub(super) const MAX_LOAD_ATTEMPTS: usize = 64;
/// Maximum fallback fonts accepted by [`crate::FontEngine::with_fallback`].
pub(super) const MAX_FALLBACKS: usize = 64;
/// Maximum automatic fallback fonts loaded per engine.
pub(super) const MAX_AUTO_FALLBACKS: usize = 8;
/// Largest fallback font file loaded automatically.
pub(super) const MAX_AUTO_FALLBACK_BYTES: u64 = 32 * 1024 * 1024;
