// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Swash token iterator construction for grapheme parsing.

use std::iter::Map;
use std::str::CharIndices;

use swash::text::cluster::Token;

pub(super) type TokenFn = fn((usize, char)) -> Token;
pub(super) type TokenIter<'a> = Map<CharIndices<'a>, TokenFn>;

pub(super) fn token((offset, ch): (usize, char)) -> Token {
    Token {
        ch,
        offset: offset as u32,
        len: ch.len_utf8() as u8,
        info: ch.into(),
        data: 0,
    }
}
