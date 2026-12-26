// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integration tests for typed error paths and fallback-chain behavior.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fonts::{FontEngine, FontError};

fn system_engine(px_size: f32) -> Option<FontEngine> {
    match FontEngine::system(px_size) {
        Ok(engine) => Some(engine),
        Err(FontError::NoFontsFound) => {
            eprintln!("skipping: no usable system fonts found");
            None
        }
        Err(other) => panic!("FontEngine::system({px_size}) failed unexpectedly: {other}"),
    }
}

fn unique_temp_path(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("fonts-it-{}-{tag}-{count}", std::process::id()))
}

fn temp_file(tag: &str, bytes: &[u8]) -> PathBuf {
    let path = unique_temp_path(tag);
    fs::write(&path, bytes).expect("write temp file");
    path
}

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

#[test]
fn invalid_sizes_are_rejected_before_io() {
    let path = Path::new("/definitely/not/a/real/font.ttf");
    for px_size in [
        0.0,
        -0.0,
        -12.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        fonts::MAX_PX_SIZE + 1.0,
    ] {
        match FontEngine::from_file(path, px_size) {
            Err(FontError::InvalidSize { px_size: reported }) => {
                assert_eq!(reported.to_bits(), px_size.to_bits());
            }
            other => panic!("expected InvalidSize for {px_size}, got {other:?}"),
        }
    }
    assert!(matches!(
        FontEngine::system(0.0),
        Err(FontError::InvalidSize { .. })
    ));
}

#[test]
fn missing_file_is_an_io_error_with_source() {
    let path = unique_temp_path("missing.ttf");
    let _ = fs::remove_file(&path);
    let err = FontEngine::from_file(&path, 16.0).expect_err("missing file must fail");
    match &err {
        FontError::Io {
            path: reported,
            source,
        } => {
            assert_eq!(reported, &path);
            assert_eq!(source.kind(), io::ErrorKind::NotFound);
        }
        other => panic!("expected Io error, got {other:?}"),
    }
    assert!(std::error::Error::source(&err).is_some());
}

#[test]
fn directory_path_is_an_io_error() {
    let dir = unique_temp_path("dir");
    fs::create_dir_all(&dir).expect("create temp dir");
    let result = FontEngine::from_file(&dir, 16.0);
    let _ = fs::remove_dir_all(&dir);
    match result {
        Err(FontError::Io { path, source }) => {
            assert_eq!(path, dir);
            assert_eq!(source.kind(), io::ErrorKind::InvalidInput);
        }
        other => panic!("expected Io error for directory, got {other:?}"),
    }
}

#[test]
fn garbage_and_empty_files_are_invalid_fonts() {
    for bytes in [&b"not a font file at all"[..], &b""[..]] {
        let path = temp_file("garbage.ttf", bytes);
        let result = FontEngine::from_file(&path, 16.0);
        let _ = fs::remove_file(&path);
        match result {
            Err(FontError::InvalidFont { path: reported }) => assert_eq!(reported, path),
            other => panic!("expected InvalidFont, got {other:?}"),
        }
    }
}
