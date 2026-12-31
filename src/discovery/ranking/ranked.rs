// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Ranked candidate record and sort key.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::tokens::NON_REGULAR;

pub(in crate::discovery) struct Ranked {
    pub(in crate::discovery) path: PathBuf,
    pub(in crate::discovery) name: String,
    preference: usize,
    style_penalty: u8,
    collection_penalty: u8,
}

impl Ranked {
    #[cfg(test)]
    pub(in crate::discovery) fn new(path: PathBuf) -> Self {
        Self::with_preferred(path, &super::preferred::PREFERRED)
    }

    pub(in crate::discovery) fn with_preferred(path: PathBuf, preferred: &[&str]) -> Self {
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

    pub(in crate::discovery) fn sort_key(&self) -> (usize, u8, u8, &str, &Path) {
        (
            self.preference,
            self.style_penalty,
            self.collection_penalty,
            &self.name,
            &self.path,
        )
    }
}
