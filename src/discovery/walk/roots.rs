// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Root discovery entry points and candidate ranking.

use std::path::PathBuf;

use super::collect::collect_font_paths;
use super::dirs::standard_font_dirs;
use super::limits::MAX_CANDIDATES;
use crate::discovery::ranking::{PREFERRED, PREFERRED_UI, Ranked};

/// Returns ranked TTF/OTF/TTC monospace candidates from the standard directories.
pub(crate) fn system_font_candidates() -> Vec<PathBuf> {
    candidates_from_roots(&standard_font_dirs())
}

/// Returns ranked TTF/OTF/TTC proportional UI sans candidates.
pub(crate) fn system_ui_candidates() -> Vec<PathBuf> {
    candidates_from_roots_with(&standard_font_dirs(), &PREFERRED_UI)
}

pub(in crate::discovery) fn candidates_from_roots(roots: &[PathBuf]) -> Vec<PathBuf> {
    candidates_from_roots_with(roots, &PREFERRED)
}

fn candidates_from_roots_with(roots: &[PathBuf], preferred: &[&str]) -> Vec<PathBuf> {
    let collected = collect_font_paths(roots);
    let mut ranked: Vec<Ranked> = collected
        .into_iter()
        .map(|path| Ranked::with_preferred(path, preferred))
        .collect();
    ranked.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    ranked.truncate(MAX_CANDIDATES);
    ranked.into_iter().map(|candidate| candidate.path).collect()
}
