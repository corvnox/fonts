// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Glyph cache bound test.

use super::support::system_engine;
use fonts::FontEngine;

#[test]
fn glyph_cache_is_bounded() {
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let total = FontEngine::MAX_CACHED_GLYPHS + 33;
    for offset in 0..total {
        let code = 0xE000_u32 + offset as u32;
        let ch = char::from_u32(code).expect("BMP private-use scalar is valid");
        let _ = engine.glyph(ch);
    }
    assert!(engine.cached_glyph_count() <= FontEngine::MAX_CACHED_GLYPHS);
    assert!(engine.cached_glyph_count() > 0);
}
