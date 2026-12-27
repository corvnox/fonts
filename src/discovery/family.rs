// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded family filtering by filename and embedded font family name.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use swash::{FontRef, StringId};

use super::walk::{MAX_CANDIDATES, candidates_from_roots, is_font_file, standard_font_dirs};
use crate::load::MAX_FONT_BYTES;

/// Maximum characters normalized from a query or font name.
const MAX_NAME_CHARS: usize = 256;
/// Maximum files opened for embedded family-name matching.
const MAX_NAME_FILES: usize = 64;
/// Maximum bytes read for one embedded-name probe.
const MAX_NAME_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// Returns ranked system font files whose filename or family name matches
/// `family`, case-insensitively with spaces, hyphens and underscores ignored.
///
/// Filename matches are ranked by the standard monospace preference. Remaining
/// candidates are probed for embedded Family/TypographicFamily/Full names with
/// a bounded file and byte budget. Returns an empty list for empty queries.
pub fn family_candidates(family: &str) -> Vec<PathBuf> {
    family_candidates_from_roots(&standard_font_dirs(), family)
}

pub(super) fn family_candidates_from_roots(roots: &[PathBuf], family: &str) -> Vec<PathBuf> {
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

/// Matches a path's filename (without separators, lowercase) against `query`.
pub(super) fn path_matches_family(path: &Path, query: &str) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    normalize_name(name, MAX_NAME_CHARS).contains(query)
}

fn font_names_match(path: &Path, query: &str) -> bool {
    if !is_font_file(path) {
        return false;
    }
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || meta.len() > MAX_NAME_FILE_BYTES || meta.len() > MAX_FONT_BYTES {
        return false;
    }
    let Ok(data) = fs::read(path) else {
        return false;
    };
    let Some(font) = FontRef::from_index(&data, 0) else {
        return false;
    };
    for string in font.localized_strings().take(64) {
        let id = string.id();
        if !matches!(
            id,
            StringId::Family | StringId::TypographicFamily | StringId::WwsFamily | StringId::Full
        ) {
            continue;
        }
        let value: String = string.chars().take(MAX_NAME_CHARS).collect();
        if normalize_name(&value, MAX_NAME_CHARS).contains(query) {
            return true;
        }
    }
    false
}

/// Lowercases alphanumerics and drops separators, bounded to `max_chars` input.
pub(super) fn normalize_name(value: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for ch in value.chars().take(max_chars) {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        }
    }
    out
}
