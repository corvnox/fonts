// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded filesystem traversal collecting font files.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::filter::is_font_file;
use super::limits::{MAX_COLLECTED, MAX_DEPTH, MAX_VISITED};

/// Walks `roots` once and returns all font files found within the budget.
pub(in crate::discovery) fn collect_font_paths(roots: &[PathBuf]) -> Vec<PathBuf> {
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
