// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Grapheme iterator state and regional-indicator pairing.

use std::ops::Range;

use swash::text::cluster::{CharCluster, Parser};

use super::regional::is_regional_indicator;
use super::tokens::TokenIter;

/// Iterator over grapheme-like cluster slices of a string.
pub struct Graphemes<'a> {
    pub(super) parser: Parser<TokenIter<'a>>,
    pub(super) cluster: CharCluster,
    pub(super) text: &'a str,
    pub(super) buffered: Option<Range<usize>>,
    pub(super) done: bool,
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
