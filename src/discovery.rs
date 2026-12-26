// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded discovery of system font files under standard directories.

use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

/// Maximum directory recursion depth below each root.
const MAX_DEPTH: usize = 8;
/// Maximum directory entries inspected across all roots.
const MAX_VISITED: usize = 16_384;
/// Maximum font files collected before ranking.
const MAX_COLLECTED: usize = 4_096;
/// Maximum ranked candidates returned to the engine.
const MAX_CANDIDATES: usize = 512;

/// Preferred monospace filename stems, best first (matched case-insensitively).
const PREFERRED: [&str; 11] = [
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
const PREFERRED_UI: [&str; 17] = [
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

/// Filename tokens that mark a non-regular (bold, italic, condensed, ...) face.
const NON_REGULAR: [&str; 10] = [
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

/// Returns ranked TTF/OTF/TTC monospace candidates from the standard directories.
pub(crate) fn system_font_candidates() -> Vec<PathBuf> {
    candidates_from_roots(&standard_font_dirs())
}

/// Returns ranked TTF/OTF/TTC proportional UI sans candidates.
pub(crate) fn system_ui_candidates() -> Vec<PathBuf> {
    candidates_from_roots_with(&standard_font_dirs(), &PREFERRED_UI)
}

fn standard_font_dirs() -> Vec<PathBuf> {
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

fn candidates_from_roots(roots: &[PathBuf]) -> Vec<PathBuf> {
    candidates_from_roots_with(roots, &PREFERRED)
}

fn candidates_from_roots_with(roots: &[PathBuf], preferred: &[&str]) -> Vec<PathBuf> {
    let mut collected = Vec::new();
    let mut visited = HashSet::new();
    let mut budget = MAX_VISITED;
    for root in roots {
        walk(root, 0, &mut visited, &mut collected, &mut budget);
    }
    let mut ranked: Vec<Ranked> = collected
        .into_iter()
        .map(|path| Ranked::with_preferred(path, preferred))
        .collect();
    ranked.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    ranked.truncate(MAX_CANDIDATES);
    ranked.into_iter().map(|candidate| candidate.path).collect()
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

fn is_font_file(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("ttf")
                || extension.eq_ignore_ascii_case("otf")
                || extension.eq_ignore_ascii_case("ttc")
        })
}

struct Ranked {
    path: PathBuf,
    name: String,
    preference: usize,
    style_penalty: u8,
    collection_penalty: u8,
}

impl Ranked {
    #[cfg(test)]
    fn new(path: PathBuf) -> Self {
        Self::with_preferred(path, &PREFERRED)
    }

    fn with_preferred(path: PathBuf, preferred: &[&str]) -> Self {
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
        // Prefer standalone TTF/OTF files over font collections (.ttc).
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

    fn sort_key(&self) -> (usize, u8, u8, &str, &Path) {
        (
            self.preference,
            self.style_penalty,
            self.collection_penalty,
            &self.name,
            &self.path,
        )
    }
}

#[cfg(test)]
mod tests;
