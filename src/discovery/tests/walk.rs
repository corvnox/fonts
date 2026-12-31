// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for font extension filtering and bounded directory walking.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use super::super::walk::{candidates_from_roots, is_font_file};

#[test]
fn font_extensions_are_matched_case_insensitively() {
    assert!(is_font_file(Path::new("a.ttf")));
    assert!(is_font_file(Path::new("a.OTF")));
    assert!(is_font_file(Path::new("a.ttc")));
    assert!(!is_font_file(Path::new("a.woff2")));
    assert!(!is_font_file(Path::new("a.ttf.bak")));
    assert!(!is_font_file(Path::new("font")));
}

#[test]
fn walk_finds_nested_fonts_and_ranks_them() {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("fonts-discovery-{}-{count}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let nested = root.join("nested");
    fs::create_dir_all(&nested).expect("create temp dir");
    fs::write(root.join("Other.otf"), b"x").expect("write font");
    fs::write(nested.join("DejaVuSansMono.ttf"), b"x").expect("write font");
    fs::write(nested.join("README.txt"), b"x").expect("write text");

    let found = candidates_from_roots(std::slice::from_ref(&root));
    let _ = fs::remove_dir_all(&root);

    assert_eq!(found.len(), 2);
    assert!(found[0].ends_with("DejaVuSansMono.ttf"));
    assert!(found[1].ends_with("Other.otf"));
}
