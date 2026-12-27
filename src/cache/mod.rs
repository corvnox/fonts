// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded cluster-keyed glyph cache.

mod glyph_cache;
mod storage;
#[cfg(test)]
mod tests;

pub(crate) use glyph_cache::GlyphCache;
