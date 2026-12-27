// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Grapheme-cluster iteration over UI text using swash's Unicode segmentation.

use std::iter::Map;
use std::ops::Range;
use std::str::CharIndices;

use swash::text::cluster::{CharCluster, Parser, Token};
use swash::text::{Codepoint, Script};

type TokenFn = fn((usize, char)) -> Token;
type TokenIter<'a> = Map<CharIndices<'a>, TokenFn>;

fn token((offset, ch): (usize, char)) -> Token {
    Token {
        ch,
        offset: offset as u32,
        len: ch.len_utf8() as u8,
        info: ch.into(),
        data: 0,
    }
}

/// Iterator over grapheme-like cluster slices of a string.
pub struct Graphemes<'a> {
    parser: Parser<TokenIter<'a>>,
    cluster: CharCluster,
    text: &'a str,
    buffered: Option<Range<usize>>,
    done: bool,
}

impl Graphemes<'_> {
    fn next_range(&mut self) -> Option<Range<usize>> {
        if let Some(range) = self.buffered.take() {
            return Some(range);
        }
        if self.done {
            return None;
        }
        loop {
            if !self.parser.next(&mut self.cluster) {
                self.done = true;
                return None;
            }
            if self.cluster.is_empty() {
                continue;
            }
            let range = self.cluster.range().to_range();
            if range.start < range.end {
                return Some(range);
            }
        }
    }
}

impl<'a> Iterator for Graphemes<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let first = self.next_range()?;
        let first_slice = self.text.get(first.clone())?;
        if !is_regional_indicator(first_slice) {
            return Some(first_slice);
        }
        let Some(second) = self.next_range() else {
            return Some(first_slice);
        };
        let second_slice = self.text.get(second.clone())?;
        if is_regional_indicator(second_slice) {
            return self.text.get(first.start..second.end);
        }
        self.buffered = Some(second);
        Some(first_slice)
    }
}

fn is_regional_indicator(slice: &str) -> bool {
    let mut chars = slice.chars();
    matches!(
        (chars.next(), chars.next()),
        (Some(ch), None) if ('\u{1F1E6}'..='\u{1F1FF}').contains(&ch)
    )
}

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
