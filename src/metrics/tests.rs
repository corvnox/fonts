// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for metric rounding helpers.

use super::rounding::{ceil_non_negative, round_non_negative};

#[test]
fn rounding_clamps_degenerate_values() {
    assert_eq!(round_non_negative(12.4), 12);
    assert_eq!(round_non_negative(12.6), 13);
    assert_eq!(round_non_negative(0.0), 0);
    assert_eq!(round_non_negative(-3.0), 0);
    assert_eq!(round_non_negative(f32::NAN), 0);
    assert_eq!(round_non_negative(f32::INFINITY), 0);
}

#[test]
fn ceil_never_undercuts_positive_advances() {
    assert_eq!(ceil_non_negative(8.0), 8);
    assert_eq!(ceil_non_negative(8.01), 9);
    assert_eq!(ceil_non_negative(0.0), 0);
    assert_eq!(ceil_non_negative(-1.0), 0);
    assert_eq!(ceil_non_negative(f64::NAN), 0);
    assert_eq!(ceil_non_negative(f64::INFINITY), 0);
}
