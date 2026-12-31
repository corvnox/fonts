// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Embedded family-name probing within bounded reads.

use std::fs;
use std::path::Path;

use swash::{FontRef, StringId};

use super::limits::{MAX_NAME_CHARS, MAX_NAME_FILE_BYTES};
use super::normalize::normalize_name;
use crate::discovery::walk::is_font_file;
use crate::load::MAX_FONT_BYTES;

pub(super) fn font_names_match(path: &Path, query: &str) -> bool {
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
