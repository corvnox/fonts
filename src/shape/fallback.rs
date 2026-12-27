// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cluster bounds, script detection, and bounded font-chain selection.

use swash::shape::Direction;
use swash::text::cluster::{CharCluster, Parser, Status, Token};
use swash::text::{BidiClass, Codepoint, Script};

use crate::load::LoadedFont;

/// Maximum scalar count accepted from one cluster string.
pub(crate) const MAX_CLUSTER_CHARS: usize = 32;
/// Maximum UTF-8 byte length accepted from one cluster string.
pub(crate) const MAX_CLUSTER_BYTES: usize = 128;

/// Truncates `cluster` to at most [`MAX_CLUSTER_CHARS`] scalars and
/// [`MAX_CLUSTER_BYTES`] bytes on a character boundary.
pub(crate) fn bounded_cluster(cluster: &str) -> &str {
    let mut end = 0;
    for (count, (offset, ch)) in cluster.char_indices().enumerate() {
        let next = offset + ch.len_utf8();
        if count >= MAX_CLUSTER_CHARS || next > MAX_CLUSTER_BYTES {
            break;
        }
        end = next;
    }
    &cluster[..end]
}

/// Picks the script used to shape `cluster`.
pub(super) fn cluster_script(cluster: &str) -> Script {
    cluster
        .chars()
        .map(|ch| ch.properties().script())
        .find(|script| !matches!(script, Script::Common | Script::Inherited | Script::Unknown))
        .unwrap_or(Script::Latin)
}

/// Picks left-to-right or right-to-left shaping from the first scalar.
pub(super) fn cluster_direction(cluster: &str) -> Direction {
    let first = cluster.chars().next();
    match first.map(|ch| ch.properties().bidi_class()) {
        Some(BidiClass::R | BidiClass::AL) => Direction::RightToLeft,
        _ => Direction::LeftToRight,
    }
}

fn tokens(cluster: &str) -> impl Iterator<Item = Token> + Clone + '_ {
    cluster.char_indices().map(|(offset, ch)| Token {
        ch,
        offset: offset as u32,
        len: ch.len_utf8() as u8,
        info: ch.into(),
        data: 0,
    })
}

/// Selects the first font in `fonts` that maps every shaping cluster of
/// `cluster` completely (including composition/decomposition attempts).
pub(crate) fn select_font(fonts: &[LoadedFont], cluster: &str) -> Option<usize> {
    if fonts.is_empty() {
        return None;
    }
    let script = cluster_script(cluster);
    for (index, loaded) in fonts.iter().enumerate() {
        let font = loaded.as_ref();
        let charmap = font.charmap();
        let mut parser = Parser::new(script, tokens(cluster));
        let mut char_cluster = CharCluster::new();
        let mut any = false;
        let mut complete = true;
        while parser.next(&mut char_cluster) {
            if char_cluster.is_empty() {
                continue;
            }
            any = true;
            if char_cluster.map(|ch| charmap.map(ch)) != Status::Complete {
                complete = false;
                break;
            }
        }
        if any && complete {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cluster_is_bounded_by_chars_and_bytes() {
        let long = "a".repeat(100);
        assert_eq!(bounded_cluster(&long).chars().count(), MAX_CLUSTER_CHARS);
        let wide = "中".repeat(100);
        assert_eq!(bounded_cluster(&wide).chars().count(), MAX_CLUSTER_CHARS);
        assert_eq!(bounded_cluster(&wide).len(), MAX_CLUSTER_CHARS * 3);
        assert_eq!(bounded_cluster(""), "");
        assert_eq!(bounded_cluster("é"), "é");
    }
}
