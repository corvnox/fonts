// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Font-chain coverage selection for a cluster.

use swash::text::cluster::{CharCluster, Parser, Status};

use super::script::cluster_script;
use super::tokens::tokens;
use crate::load::LoadedFont;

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
