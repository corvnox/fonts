// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Automatic fallback discovery for a primary font path.

use std::collections::HashSet;
use std::path::Path;

use super::limits::{MAX_AUTO_FALLBACK_BYTES, MAX_AUTO_FALLBACKS};
use crate::discovery::{is_cjk_font_name, system_fallback_candidates};
use crate::load::{LoadedFont, load_font};

/// Loads a bounded set of system fallback fonts for glyphs missing from the
/// primary face, skipping color-bitmap-only fonts and oversized files.
pub(super) fn auto_fallbacks(primary: &Path) -> Vec<LoadedFont> {
    let mut seen = HashSet::new();
    if let Some(name) = primary.file_name().and_then(|value| value.to_str()) {
        seen.insert(name.to_ascii_lowercase());
    }
    let mut loaded = Vec::new();
    let mut loaded_cjk = false;
    for path in system_fallback_candidates() {
        if loaded.len() >= MAX_AUTO_FALLBACKS {
            break;
        }
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        let cjk = is_cjk_font_name(name);
        if cjk && loaded_cjk {
            continue;
        }
        if !seen.insert(lower) {
            continue;
        }
        let size_ok = std::fs::metadata(&path)
            .map(|meta| meta.is_file() && meta.len() <= MAX_AUTO_FALLBACK_BYTES)
            .unwrap_or(false);
        if !size_ok {
            continue;
        }
        if let Ok(font) = load_font(&path) {
            if cjk {
                loaded_cjk = true;
            }
            loaded.push(font);
        }
    }
    loaded
}
