// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Validation of requested pixel sizes.

use super::limits::MAX_PX_SIZE;
use crate::error::FontError;

/// Rejects non-finite, non-positive, and oversized pixel sizes.
pub(crate) fn validate_size(px_size: f32) -> Result<(), FontError> {
    if px_size.is_finite() && px_size > 0.0 && px_size <= MAX_PX_SIZE {
        Ok(())
    } else {
        Err(FontError::InvalidSize { px_size })
    }
}
