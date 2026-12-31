// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cache mutation and eviction operations.

use super::limits::MAX_GLYPHS;
use super::table::CacheStorage;
use crate::raster::RasterGlyph;

impl CacheStorage {
    /// Inserts an ASCII slot, clearing the cache first when full.
    pub(in crate::cache) fn insert_ascii(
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

    /// Inserts a non-ASCII cluster, clearing the cache first when full.
    pub(in crate::cache) fn insert_cluster(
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
    pub(in crate::cache) fn clear(&mut self) {
        for slot in self.ascii.iter_mut() {
            *slot = None;
        }
        self.clusters.clear();
        self.len = 0;
    }
}
