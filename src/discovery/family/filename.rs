// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Filename matching against normalized family queries.

use std::path::Path;

use super::limits::MAX_NAME_CHARS;
use super::normalize::normalize_name;

/// Matches a path's filename (without separators, lowercase) against `query`.
pub(in crate::discovery) fn path_matches_family(path: &Path, query: &str) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    normalize_name(name, MAX_NAME_CHARS).contains(query)
}
