// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Invalid font content error paths.

use std::fs;

use super::support::temp_file;
use fonts::{FontEngine, FontError};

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
