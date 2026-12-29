// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integration tests for automatic fallback font loading and glyph resolution.

use fonts::{FontEngine, FontError};

fn system_engine(px_size: f32) -> Option<FontEngine> {
    match FontEngine::system(px_size) {
        Ok(engine) => Some(engine),
        Err(FontError::NoFontsFound) => {
            eprintln!("skipping: no usable system fonts found");
            None
        }
        Err(other) => panic!("FontEngine::system({px_size}) failed unexpectedly: {other}"),
    }
}

#[test]
fn system_engine_loads_bounded_deterministic_fallbacks() {
    let Some(first) = system_engine(16.0) else {
        return;
    };
    assert!(first.fallback_count() <= 8);
    let second = FontEngine::system(16.0).expect("second discovery should succeed");
    assert_eq!(first.fallback_count(), second.fallback_count());
}

#[test]
fn installed_nerd_font_fallback_resolves_private_use_icon() {
    if fonts::family_candidates("Hack Nerd Font").is_empty() {
        eprintln!("skipping: Hack Nerd Font is not installed");
        return;
    }
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    let replacement = engine
        .glyph('\u{10FFFD}')
        .expect("unsupported scalar resolves to replacement")
        .clone();
    let icon = engine
        .glyph('\u{f418}')
        .expect("Nerd Font private-use glyph resolves");
    assert!(icon.coverage.iter().any(|&pixel| pixel > 0));
    assert_ne!(
        icon, &replacement,
        "U+F418 must resolve from the fallback chain, not the replacement glyph"
    );
}

#[test]
fn installed_cjk_fallback_resolves_japanese_and_chinese_glyphs() {
    if fonts::family_candidates("CJK").is_empty() {
        eprintln!("skipping: no CJK fallback font is installed");
        return;
    }
    let Some(mut engine) = system_engine(16.0) else {
        return;
    };
    assert!(engine.fallback_count() <= 8);
    let replacement = engine
        .glyph('\u{10FFFD}')
        .expect("unsupported scalar resolves to replacement")
        .clone();
    for ch in [
        'あ', 'ア', '漢', '字', '中', '文', '日', '本', '語', '東', '京',
    ] {
        let glyph = engine.glyph(ch).expect("CJK glyph resolves");
        assert!(
            glyph.coverage.iter().any(|&pixel| pixel > 0),
            "U+{:04X} {ch} must have ink",
            ch as u32
        );
        assert_ne!(
            glyph, &replacement,
            "U+{:04X} {ch} must come from a CJK fallback, not the replacement glyph",
            ch as u32
        );
    }
}
