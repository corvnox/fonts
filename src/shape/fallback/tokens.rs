// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cluster string to swash token conversion.

use swash::text::cluster::Token;

pub(super) fn tokens(cluster: &str) -> impl Iterator<Item = Token> + Clone + '_ {
    cluster.char_indices().map(|(offset, ch)| Token {
        ch,
        offset: offset as u32,
        len: ch.len_utf8() as u8,
        info: ch.into(),
        data: 0,
    })
}
