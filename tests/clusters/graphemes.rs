// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Grapheme segmentation integration tests.

use fonts::graphemes;

#[test]
fn exported_graphemes_keep_sequences_whole() {
    assert_eq!(
        graphemes("e\u{0301}x").collect::<Vec<_>>(),
        ["e\u{0301}", "x"]
    );
    assert_eq!(graphemes("🇦🇷").collect::<Vec<_>>(), ["🇦🇷"]);
    let family = "👨\u{200d}👩\u{200d}👧";
    assert_eq!(graphemes(family).collect::<Vec<_>>(), [family]);
    assert!(graphemes("").next().is_none());
}
