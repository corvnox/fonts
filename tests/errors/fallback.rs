// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Best-effort fallback and cache invalidation behavior.

use std::fs;

use super::support::{system_engine, unique_temp_path};
use fonts::{FontEngine, FontError};

#[test]
fn fallbacks_are_best_effort_and_cache_is_invalidated_on_add() {
    let Some(system) = system_engine(14.0) else {
        return;
    };
    let primary = system.primary_path().to_path_buf();
    let missing = unique_temp_path("missing-fallback.ttf");
    let _ = fs::remove_file(&missing);

    let mut engine =
        FontEngine::with_fallback(&primary, [missing.as_path(), primary.as_path()], 14.0)
            .expect("primary font should load");
    assert_eq!(engine.fallback_count(), 1, "missing fallback is skipped");

    assert!(engine.glyph('A').is_some());
    assert!(engine.cached_glyph_count() > 0);

    engine
        .add_fallback_file(&primary)
        .expect("primary font can also be added as a fallback");
    assert_eq!(engine.fallback_count(), 2);
    assert_eq!(
        engine.cached_glyph_count(),
        0,
        "adding a fallback must invalidate cached glyphs"
    );

    let err = engine
        .add_fallback_file(&missing)
        .expect_err("missing fallback should fail");
    assert!(matches!(err, FontError::Io { .. }));
    assert_eq!(
        engine.fallback_count(),
        2,
        "failed add leaves engine unchanged"
    );
    assert!(engine.glyph('\u{10FFFD}').is_some());
}
