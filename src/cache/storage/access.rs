// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Read-only cache table accessors.

use super::table::CacheStorage;
use crate::raster::RasterGlyph;

impl CacheStorage {
    /// Returns the cached slot for an ASCII slot index, if present.
    pub(in crate::cache) fn get_ascii(&self, index: usize) -> Option<Option<&RasterGlyph>> {
        self.ascii
            .get(index)
            .and_then(|slot| slot.as_ref())
            .map(|slot| slot.as_ref())
    }

    /// Returns the cached slot for a non-ASCII cluster, if present.
    pub(in crate::cache) fn get_cluster(&self, cluster: &str) -> Option<Option<&RasterGlyph>> {
        self.clusters.get(cluster).map(|slot| slot.as_ref())
    }

    /// Returns the number of cached clusters.
    pub(in crate::cache) fn len(&self) -> usize {
        self.len
    }

    #[cfg(test)]
    pub(in crate::cache) fn cluster_map_len(&self) -> usize {
        self.clusters.len()
    }

    #[cfg(test)]
    pub(in crate::cache) fn cluster_map_capacity(&self) -> usize {
        self.clusters.capacity()
    }
}
