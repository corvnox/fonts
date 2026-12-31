// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Numeric sanitizers for advances and rasterizer offsets.

/// Clamps a pen advance to a finite non-negative value.
pub(crate) fn sanitize_advance(advance: f32) -> f32 {
    if advance.is_finite() && advance > 0.0 {
        advance
    } else {
        0.0
    }
}

/// Signed finite value or zero, used for rasterizer offsets.
pub(crate) fn sanitize_offset(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(-1_000_000.0, 1_000_000.0)
    } else {
        0.0
    }
}
