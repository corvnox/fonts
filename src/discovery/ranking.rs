// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Deterministic ranking of discovered font files.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Preferred monospace filename stems, best first (matched case-insensitively).
pub(super) const PREFERRED: [&str; 11] = [
    "dejavusansmono",
    "liberationmono",
    "notosansmono",
    "jetbrainsmono",
    "firacode",
    "hack",
    "ubuntumono",
    "sourcecodepro",
    "inconsolata",
    "cascadiamono",
    "courier",
];

/// Preferred proportional UI sans-serif filename stems, best first.
pub(super) const PREFERRED_UI: [&str; 17] = [
    "inter-",
    "inter.",
    "sfpro",
    "sf-pro",
    "robotosans",
    "notosans-regular",
    "notosans-variable",
    "cantarell",
    "adwaitasans",
    "liberationsans",
    "dejavusans.ttf",
    "dejavusans-",
    "ubuntusans",
    "source-sans",
    "sourcesans",
    "segoeui",
    "helvetica",
];

/// Preferred fallback filename stems for missing glyphs, best first.
///
/// CJK families are loaded before generic symbol fonts so Japanese and Chinese
/// text resolves without waiting behind unrelated fallbacks. Sans faces are
/// preferred over serif; non-regular faces are filtered by the fallback pass.
pub(super) const PREFERRED_FALLBACK: [&str; 31] = [
    "nerdfont",
    "nerd-font",
    "powerline",
    "fontawesome",
    "awesome",
    "notosanscjk",
    "notosansmonocjk",
    "sourcehansans",
    "sourcehansanscn",
    "wenquanyimicrohei",
    "wqy",
    "droidfallback",
    "droidsansfallback",
    "ipaexgothic",
    "ipagothic",
    "ipamona",
    "takao",
    "vlgothic",
    "cjk",
    "sourcehanserif",
    "notoserifcjk",
    "emoji",
    "symbols",
    "symbola",
    "dejavusans.ttf",
    "dejavusans-",
    "notosans-regular",
    "notosans-variable",
    "liberationsans",
    "freeserif",
    "freesans",
];

/// Filename tokens that mark a non-regular (bold, italic, condensed, ...) face.
pub(super) const NON_REGULAR: [&str; 10] = [
    "bold",
    "italic",
    "oblique",
    "black",
    "thin",
    "light",
    "medium",
    "extra",
    "semi",
    "condensed",
];

pub(super) struct Ranked {
    pub(super) path: PathBuf,
    pub(super) name: String,
    preference: usize,
    style_penalty: u8,
    collection_penalty: u8,
}

impl Ranked {
    #[cfg(test)]
    pub(super) fn new(path: PathBuf) -> Self {
        Self::with_preferred(path, &PREFERRED)
    }

    pub(super) fn with_preferred(path: PathBuf, preferred: &[&str]) -> Self {
        let name = path
            .file_name()
            .and_then(OsStr::to_str)
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        let preference = preferred
            .iter()
            .position(|stem| name.contains(stem))
            .unwrap_or(preferred.len());
        let style_penalty = u8::from(NON_REGULAR.iter().any(|token| name.contains(token)));
        let collection_penalty = u8::from(
            path.extension()
                .and_then(OsStr::to_str)
                .is_some_and(|extension| extension.eq_ignore_ascii_case("ttc")),
        );
        Self {
            path,
            name,
            preference,
            style_penalty,
            collection_penalty,
        }
    }

    pub(super) fn sort_key(&self) -> (usize, u8, u8, &str, &Path) {
        (
            self.preference,
            self.style_penalty,
            self.collection_penalty,
            &self.name,
            &self.path,
        )
    }
}
