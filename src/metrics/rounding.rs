// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Rounding helpers for metric values.

/// Rounds a finite positive value to `u32`, mapping non-positive/NaN values to `0`.
pub(super) fn round_non_negative(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        value.round().clamp(0.0, u32::MAX as f32) as u32
    } else {
        0
    }
}

/// Ceils a finite positive value to `u32`, mapping non-positive/NaN values to `0`.
pub(super) fn ceil_non_negative(value: f64) -> u32 {
    if value.is_finite() && value > 0.0 {
        value.ceil().clamp(0.0, f64::from(u32::MAX)) as u32
    } else {
        0
    }
}
