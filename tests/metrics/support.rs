// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Shared system-font test helper.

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
