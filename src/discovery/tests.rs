// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for discovery ranking, extension filtering, and bounded walking.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::{PREFERRED_UI, Ranked, candidates_from_roots, is_font_file};

#[test]
fn ranking_prefers_known_monospace_regular_faces() {
    let mut faces = [
        Ranked::new(PathBuf::from("/fonts/UnknownMono.ttf")),
        Ranked::new(PathBuf::from("/fonts/LiberationMono-Bold.ttf")),
        Ranked::new(PathBuf::from("/fonts/LiberationMono-Regular.ttc")),
        Ranked::new(PathBuf::from("/fonts/LiberationMono-Regular.ttf")),
        Ranked::new(PathBuf::from("/fonts/DejaVuSansMono-Bold.ttf")),
        Ranked::new(PathBuf::from("/fonts/DejaVuSansMono.ttf")),
    ];
    faces.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    let names: Vec<&str> = faces.iter().map(|face| face.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "dejavusansmono.ttf",
            "dejavusansmono-bold.ttf",
            "liberationmono-regular.ttf",
            "liberationmono-regular.ttc",
            "liberationmono-bold.ttf",
            "unknownmono.ttf",
        ]
    );
}

#[test]
fn ui_ranking_prefers_regular_sans_faces() {
    let mut faces = [
        Ranked::with_preferred(
            PathBuf::from("/fonts/NotoSans-Arabic-Regular.ttf"),
            &PREFERRED_UI,
        ),
        Ranked::with_preferred(PathBuf::from("/fonts/DejaVuSans-Bold.ttf"), &PREFERRED_UI),
        Ranked::with_preferred(PathBuf::from("/fonts/DejaVuSans.ttf"), &PREFERRED_UI),
        Ranked::with_preferred(PathBuf::from("/fonts/Inter-Regular.ttf"), &PREFERRED_UI),
        Ranked::with_preferred(PathBuf::from("/fonts/NotoSans-Regular.ttf"), &PREFERRED_UI),
    ];
    faces.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    let names: Vec<&str> = faces.iter().map(|face| face.name.as_str()).collect();
    assert_eq!(names[0], "inter-regular.ttf");
    assert_eq!(names[1], "notosans-regular.ttf");
    assert!(names.contains(&"dejavusans.ttf"));
}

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
