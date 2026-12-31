// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Filesystem and path I/O error paths.

use std::fs;
use std::io;

use super::support::unique_temp_path;
use fonts::{FontEngine, FontError};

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
