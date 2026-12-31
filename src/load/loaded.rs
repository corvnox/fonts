// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Owned validated font file representation.

use swash::{CacheKey, FontRef};

/// An owned, validated font file face 0.
///
/// The bytes stay resident so `FontRef` views can be materialized cheaply
/// without re-reading or re-validating the file. The cache key is captured at
/// load time so swash's internal caches keep hitting across lookups.
#[derive(Clone)]
pub(crate) struct LoadedFont {
    pub(super) data: Vec<u8>,
    pub(super) offset: u32,
    pub(super) key: CacheKey,
}

impl LoadedFont {
    /// Returns a borrowed swash view of the loaded face.
    pub(crate) fn as_ref(&self) -> FontRef<'_> {
        FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        }
    }
}
