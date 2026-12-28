// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded filesystem walk over standard font directories.

use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use super::ranking::{PREFERRED, PREFERRED_UI, Ranked};

/// Maximum directory recursion depth below each root.
const MAX_DEPTH: usize = 8;
/// Maximum directory entries inspected across all roots.
const MAX_VISITED: usize = 16_384;
/// Maximum font files collected before ranking.
const MAX_COLLECTED: usize = 4_096;
/// Maximum ranked candidates returned to the engine.
pub(super) const MAX_CANDIDATES: usize = 512;

/// Returns ranked TTF/OTF/TTC monospace candidates from the standard directories.
pub(crate) fn system_font_candidates() -> Vec<PathBuf> {
    candidates_from_roots(&standard_font_dirs())
}

/// Returns ranked TTF/OTF/TTC proportional UI sans candidates.
pub(crate) fn system_ui_candidates() -> Vec<PathBuf> {
    candidates_from_roots_with(&standard_font_dirs(), &PREFERRED_UI)
}

pub(super) fn standard_font_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/usr/share/fonts"),
        PathBuf::from("/usr/local/share/fonts"),
    ];
    if let Some(home) = env::var_os("HOME").filter(|value| !value.is_empty()) {
        let home = PathBuf::from(home);
        dirs.push(home.join(".local/share/fonts"));
        dirs.push(home.join(".fonts"));
    }
    dirs
}

pub(super) fn candidates_from_roots(roots: &[PathBuf]) -> Vec<PathBuf> {
    candidates_from_roots_with(roots, &PREFERRED)
}

pub(super) fn candidates_from_roots_with(roots: &[PathBuf], preferred: &[&str]) -> Vec<PathBuf> {
    let collected = collect_font_paths(roots);
    let mut ranked: Vec<Ranked> = collected
        .into_iter()
        .map(|path| Ranked::with_preferred(path, preferred))
        .collect();
    ranked.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    ranked.truncate(MAX_CANDIDATES);
    ranked.into_iter().map(|candidate| candidate.path).collect()
}

/// Walks `roots` once and returns all font files found within the budget.
pub(super) fn collect_font_paths(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut collected = Vec::new();
    let mut visited = HashSet::new();
    let mut budget = MAX_VISITED;
    for root in roots {
        walk(root, 0, &mut visited, &mut collected, &mut budget);
    }
    collected
}

fn walk(
    dir: &Path,
    depth: usize,
    visited: &mut HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
    budget: &mut usize,
) {
    if depth > MAX_DEPTH || *budget == 0 || out.len() >= MAX_COLLECTED {
        return;
    }
    let Ok(canonical) = fs::canonicalize(dir) else {
        return;
    };
    if !visited.insert(canonical) {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = read_dir.filter_map(Result::ok).collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        if *budget == 0 || out.len() >= MAX_COLLECTED {
            break;
        }
        *budget -= 1;
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            walk(&path, depth + 1, visited, out, budget);
        } else if file_type.is_file() {
            if is_font_file(&path) {
                out.push(path);
            }
        } else if file_type.is_symlink() {
            match fs::metadata(&path) {
                Ok(meta) if meta.is_dir() => walk(&path, depth + 1, visited, out, budget),
                Ok(meta) if meta.is_file() && is_font_file(&path) => out.push(path),
                _ => {}
            }
        }
    }
}

pub(super) fn is_font_file(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("ttf")
                || extension.eq_ignore_ascii_case("otf")
                || extension.eq_ignore_ascii_case("ttc")
        })
}
