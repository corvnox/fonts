// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cache storage tables and their initializer.

use std::array;
use std::collections::HashMap;

use super::limits::ASCII_SLOTS;
use crate::raster::RasterGlyph;

/// `None` means "not cached", `Some(None)` caches a control character, and
/// `Some(Some(glyph))` caches a resolved glyph.
type CacheSlot = Option<Option<RasterGlyph>>;

/// Direct ASCII table plus lazily allocated cluster map under one entry budget.
pub(in crate::cache) struct CacheStorage {
    pub(super) ascii: Box<[CacheSlot; ASCII_SLOTS]>,
    pub(super) clusters: HashMap<String, Option<RasterGlyph>>,
    pub(super) len: usize,
}

impl Default for CacheStorage {
    fn default() -> Self {
        Self {
            ascii: Box::new(array::from_fn(|_| None)),
            clusters: HashMap::new(),
            len: 0,
        }
    }
}
