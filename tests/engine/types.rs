// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Public type thread-safety tests.

use fonts::{FontEngine, FontError, FontMetrics, RasterGlyph};

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn public_types_are_send_and_sync() {
    assert_send_sync::<FontEngine>();
    assert_send_sync::<FontError>();
    assert_send_sync::<FontMetrics>();
    assert_send_sync::<RasterGlyph>();
}
