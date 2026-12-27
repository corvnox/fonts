// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Storage tables and bounded slot operations for the glyph cache.

use std::array;
use std::collections::HashMap;

use crate::raster::RasterGlyph;

/// Number of single-byte ASCII slots with direct indexing (no hashing).
pub(super) const ASCII_SLOTS: usize = 128;

/// Maximum number of clusters cached before the cache is cleared.
pub(super) const MAX_GLYPHS: usize = 4096;

/// `None` means "not cached", `Some(None)` caches a control character, and
/// `Some(Some(glyph))` caches a resolved glyph.
type CacheSlot = Option<Option<RasterGlyph>>;

/// Direct ASCII table plus lazily allocated cluster map under one entry budget.
pub(super) struct CacheStorage {
    ascii: Box<[CacheSlot; ASCII_SLOTS]>,
    clusters: HashMap<String, Option<RasterGlyph>>,
    len: usize,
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

impl CacheStorage {
    /// Returns the cached slot for an ASCII slot index, if present.
    pub(super) fn get_ascii(&self, index: usize) -> Option<Option<&RasterGlyph>> {
        self.ascii
            .get(index)
            .and_then(|slot| slot.as_ref())
            .map(|slot| slot.as_ref())
    }

    /// Inserts an ASCII slot, clearing the cache first when full.
    pub(super) fn insert_ascii(
        &mut self,
        index: usize,
        glyph: Option<RasterGlyph>,
    ) -> Option<&RasterGlyph> {
        let was_empty = self.ascii.get(index)?.is_none();
        if was_empty {
            self.make_room();
            *self.ascii.get_mut(index)? = Some(glyph);
            self.len += 1;
        } else {
            *self.ascii.get_mut(index)? = Some(glyph);
        }
        self.ascii.get(index)?.as_ref().and_then(Option::as_ref)
    }

    /// Returns the cached slot for a non-ASCII cluster, if present.
    pub(super) fn get_cluster(&self, cluster: &str) -> Option<Option<&RasterGlyph>> {
        self.clusters.get(cluster).map(|slot| slot.as_ref())
    }

    /// Inserts a non-ASCII cluster, clearing the cache first when full.
    pub(super) fn insert_cluster(
        &mut self,
        cluster: &str,
        glyph: Option<RasterGlyph>,
    ) -> Option<&RasterGlyph> {
        if self.len >= MAX_GLYPHS && !self.clusters.contains_key(cluster) {
            self.clear();
        }
        if let Some(slot) = self.clusters.get_mut(cluster) {
            *slot = glyph;
        } else {
            self.clusters.insert(cluster.to_owned(), glyph);
            self.len += 1;
        }
        self.clusters.get(cluster).and_then(|slot| slot.as_ref())
    }

    /// Clears every table when the shared entry budget is exhausted.
    fn make_room(&mut self) {
        if self.len >= MAX_GLYPHS {
            self.clear();
        }
    }

    /// Drops every cached entry, retaining internal map capacity for reuse.
    pub(super) fn clear(&mut self) {
        for slot in self.ascii.iter_mut() {
            *slot = None;
        }
        self.clusters.clear();
        self.len = 0;
    }

    /// Returns the number of cached clusters.
    pub(super) fn len(&self) -> usize {
        self.len
    }

    #[cfg(test)]
    pub(super) fn cluster_map_len(&self) -> usize {
        self.clusters.len()
    }

    #[cfg(test)]
    pub(super) fn cluster_map_capacity(&self) -> usize {
        self.clusters.capacity()
    }
}
