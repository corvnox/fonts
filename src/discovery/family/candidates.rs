// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Family candidate collection and ranking order.

use std::collections::HashSet;
use std::path::PathBuf;

use super::embedded::font_names_match;
use super::filename::path_matches_family;
use super::limits::{MAX_NAME_CHARS, MAX_NAME_FILES};
use super::normalize::normalize_name;
use crate::discovery::walk::{MAX_CANDIDATES, candidates_from_roots, standard_font_dirs};

/// Returns ranked system font files whose filename or family name matches
/// `family`, case-insensitively with spaces, hyphens and underscores ignored.
///
/// Filename matches are ranked by the standard monospace preference. Remaining
/// candidates are probed for embedded Family/TypographicFamily/Full names with
/// a bounded file and byte budget. Returns an empty list for empty queries.
pub fn family_candidates(family: &str) -> Vec<PathBuf> {
    family_candidates_from_roots(&standard_font_dirs(), family)
}

pub(in crate::discovery) fn family_candidates_from_roots(
    roots: &[PathBuf],
    family: &str,
) -> Vec<PathBuf> {
    let query = normalize_name(family, MAX_NAME_CHARS);
    if query.is_empty() {
        return Vec::new();
    }
    let candidates = candidates_from_roots(roots);
    let mut matched = Vec::new();
    let mut seen = HashSet::new();
    let mut rest = Vec::new();
    for path in candidates {
        if path_matches_family(&path, &query) {
            if seen.insert(path.clone()) && matched.len() < MAX_CANDIDATES {
                matched.push(path);
            }
        } else {
            rest.push(path);
        }
    }
    for path in rest.into_iter().take(MAX_NAME_FILES) {
        if matched.len() >= MAX_CANDIDATES {
            break;
        }
        if font_names_match(&path, &query) && seen.insert(path.clone()) {
            matched.push(path);
        }
    }
    matched
}
