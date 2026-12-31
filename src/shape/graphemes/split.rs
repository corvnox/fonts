// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Grapheme iterator constructor.

use swash::text::cluster::{CharCluster, Parser};
use swash::text::{Codepoint, Script};

use super::iterator::Graphemes;
use super::tokens::{TokenFn, token};

/// Splits `text` into grapheme clusters suitable for [`crate::FontEngine::glyph_cluster`].
///
/// Segmentation uses swash's script-aware Unicode cluster rules (combining
/// marks, ZWJ emoji, regional indicator pairs, keycaps, and variation
/// selectors stay with their base). Empty input yields an empty iterator.
pub fn graphemes(text: &str) -> Graphemes<'_> {
    let script = text
        .chars()
        .map(|ch| ch.properties().script())
        .find(|script| !matches!(script, Script::Common | Script::Inherited | Script::Unknown))
        .unwrap_or(Script::Latin);
    let tokens = text.char_indices().map(token as TokenFn);
    Graphemes {
        parser: Parser::new(script, tokens),
        cluster: CharCluster::new(),
        text,
        buffered: None,
        done: false,
    }
}
