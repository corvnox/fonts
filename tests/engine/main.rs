// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integration tests for discovery, metrics, rasterization, and caching.
//!
//! Tests that need a real font call `FontEngine::system` and skip cleanly when
//! no usable system font exists, so the suite does not hard-require a specific
//! font family.

mod cache;
mod discovery;
mod glyph;
mod resize;
mod support;
mod types;
mod with_px_size;
