// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Pixel size validation error paths.

use std::path::Path;

use fonts::{FontEngine, FontError};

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
