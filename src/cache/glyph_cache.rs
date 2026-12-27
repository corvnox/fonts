// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Public cache facade: ASCII fast-path classification and shared entry budget.

use super::storage::{ASCII_SLOTS, CacheStorage, MAX_GLYPHS};
use crate::raster::RasterGlyph;

/// Per-cluster glyph cache with a hard entry limit.
///
/// Single ASCII characters use a fixed direct-indexed table, so the common
/// terminal path avoids hashing and map probing. All other clusters (including
/// single non-ASCII scalars, combining sequences, and emoji) use a `HashMap`
/// allocated lazily on first lookup. Both tables share one entry budget and are
/// cleared together when it is exceeded.
#[derive(Default)]
pub(crate) struct GlyphCache {
    storage: CacheStorage,
}

impl GlyphCache {
    /// Maximum number of clusters cached before the cache is cleared.
    pub(crate) const MAX_GLYPHS: usize = MAX_GLYPHS;

    /// Returns the cached slot for an ASCII byte (`0..128`), if present.
    pub(crate) fn get_ascii(&self, byte: u8) -> Option<Option<&RasterGlyph>> {
        let index = usize::from(byte);
        if index >= ASCII_SLOTS {
            return None;
        }
        self.storage.get_ascii(index)
    }

    /// Inserts an ASCII byte slot, clearing the cache first when full.
    pub(crate) fn insert_ascii(
        &mut self,
        byte: u8,
        glyph: Option<RasterGlyph>,
    ) -> Option<&RasterGlyph> {
        let index = usize::from(byte);
        if index >= ASCII_SLOTS {
            return None;
        }
        self.storage.insert_ascii(index, glyph)
    }

    /// Returns the cached slot for `cluster`, if present.
    ///
    /// The outer `Option` distinguishes an absent entry from a cached control
    /// cluster (`Some(None)`).
    pub(crate) fn get(&self, cluster: &str) -> Option<Option<&RasterGlyph>> {
        if let Some(index) = ascii_index(cluster) {
            return self.storage.get_ascii(index);
        }
        self.storage.get_cluster(cluster)
    }

    /// Inserts `glyph` for `cluster`, clearing the cache first when full.
    pub(crate) fn insert(
        &mut self,
        cluster: &str,
        glyph: Option<RasterGlyph>,
    ) -> Option<&RasterGlyph> {
        if let Some(index) = ascii_index(cluster) {
            return self.storage.insert_ascii(index, glyph);
        }
        self.storage.insert_cluster(cluster, glyph)
    }

    /// Drops every cached entry, retaining internal map capacity for reuse.
    pub(crate) fn clear(&mut self) {
        self.storage.clear();
    }

    /// Returns the number of cached clusters.
    pub(crate) fn glyph_count(&self) -> usize {
        self.storage.len()
    }

    #[cfg(test)]
    pub(super) fn cluster_map_len(&self) -> usize {
        self.storage.cluster_map_len()
    }

    #[cfg(test)]
    pub(super) fn cluster_map_capacity(&self) -> usize {
        self.storage.cluster_map_capacity()
    }
}

fn ascii_index(cluster: &str) -> Option<usize> {
    let bytes = cluster.as_bytes();
    if bytes.len() == 1 && bytes[0] < ASCII_SLOTS as u8 {
        Some(usize::from(bytes[0]))
    } else {
        None
    }
}
