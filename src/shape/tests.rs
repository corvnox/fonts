// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for grapheme segmentation and shaping bounds.

use super::graphemes;

#[test]
fn graphemes_keep_marks_and_emoji_sequences_together() {
    assert_eq!(
        graphemes("e\u{0301}x").collect::<Vec<_>>(),
        ["e\u{0301}", "x"]
    );
    let family = "👨\u{200d}👩\u{200d}👧\u{200d}👦";
    assert_eq!(graphemes(family).collect::<Vec<_>>(), [family]);
    assert_eq!(graphemes("🇦🇷").count(), 1);
    assert_eq!(graphemes("1\u{fe0f}\u{20e3}").count(), 1);
    assert_eq!(graphemes("a\u{fe0f}").count(), 1);
    assert!(graphemes("").next().is_none());
    assert_eq!(graphemes("ab").collect::<Vec<_>>(), ["a", "b"]);
}
