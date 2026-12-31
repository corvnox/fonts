// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Family discovery integration tests.

use super::support::system_engine;
use fonts::{FontEngine, FontError};

#[test]
fn family_discovery_selects_matching_primary_font() {
    let Some(system) = system_engine(16.0) else {
        return;
    };
    let path = system.primary_path().to_path_buf();
    let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
        return;
    };
    let engine = FontEngine::from_family(stem, 16.0).expect("family should match its own file");
    assert_eq!(engine.metrics(), system.metrics());
    assert!(engine.primary_path().is_file());
    assert!(matches!(
        FontEngine::from_family("", 16.0),
        Err(FontError::NoFontsFound)
    ));
    assert!(matches!(
        FontEngine::from_family("definitely-no-such-family-xyz", 16.0),
        Err(FontError::NoFontsFound)
    ));
}
