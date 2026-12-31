// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for pixel-size validation.

use super::limits::MAX_PX_SIZE;
use super::validate::validate_size;
use crate::error::FontError;

#[test]
fn valid_sizes_are_accepted() {
    assert!(validate_size(1.0).is_ok());
    assert!(validate_size(16.0).is_ok());
    assert!(validate_size(MAX_PX_SIZE).is_ok());
}

#[test]
fn invalid_sizes_are_rejected() {
    for px_size in [
        0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        MAX_PX_SIZE * 2.0,
    ] {
        let err = validate_size(px_size).expect_err("size should be rejected");
        match err {
            FontError::InvalidSize { px_size: reported } => {
                assert_eq!(reported.to_bits(), px_size.to_bits());
            }
            other => panic!("expected InvalidSize, got {other:?}"),
        }
    }
}
