// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for family name matching.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use super::super::family::{family_candidates_from_roots, normalize_name, path_matches_family};

#[test]
fn family_matching_ignores_case_and_separators() {
    assert_eq!(normalize_name("DejaVu Sans Mono", 64), "dejavusansmono");
    assert_eq!(
        normalize_name("jetbrains_mono-regular.ttf", 64),
        "jetbrainsmonoregularttf"
    );
    let path = Path::new("/fonts/JetBrainsMono-Regular.ttf");
    assert!(path_matches_family(path, "jetbrainsmono"));
    assert!(path_matches_family(
        path,
        &normalize_name("JETBRAINS MONO", 64)
    ));
    assert!(!path_matches_family(path, "fira"));

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("fonts-family-{}-{count}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create temp dir");
    fs::write(root.join("FiraCode-Regular.ttf"), b"not a real font").expect("write fira");
    fs::write(root.join("OtherMono.ttf"), b"not a real font").expect("write other");

    let found = family_candidates_from_roots(std::slice::from_ref(&root), "fira code");
    let none = family_candidates_from_roots(std::slice::from_ref(&root), "missing");
    let empty = family_candidates_from_roots(std::slice::from_ref(&root), "   ");
    let _ = fs::remove_dir_all(&root);

    assert_eq!(found.len(), 1);
    assert!(found[0].ends_with("FiraCode-Regular.ttf"));
    assert!(none.is_empty());
    assert!(empty.is_empty());
}
