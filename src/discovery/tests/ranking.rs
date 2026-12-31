// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for deterministic font candidate ranking.

use std::path::PathBuf;

use super::super::ranking::{PREFERRED_UI, Ranked};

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
