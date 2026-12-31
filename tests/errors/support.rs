// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Shared system-font and temporary-path helpers.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use fonts::{FontEngine, FontError};

pub(super) fn system_engine(px_size: f32) -> Option<FontEngine> {
    match FontEngine::system(px_size) {
        Ok(engine) => Some(engine),
        Err(FontError::NoFontsFound) => {
            eprintln!("skipping: no usable system fonts found");
            None
        }
        Err(other) => panic!("FontEngine::system({px_size}) failed unexpectedly: {other}"),
    }
}

pub(super) fn unique_temp_path(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("fonts-it-{}-{tag}-{count}", std::process::id()))
}

pub(super) fn temp_file(tag: &str, bytes: &[u8]) -> PathBuf {
    let path = unique_temp_path(tag);
    fs::write(&path, bytes).expect("write temp file");
    path
}
