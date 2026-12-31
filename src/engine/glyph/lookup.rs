// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Public glyph and cluster lookup methods on the engine.

use super::resolve::{resolve_cluster, resolve_single};
use crate::engine::FontEngine;
use crate::raster::RasterGlyph;
use crate::shape::bounded_cluster;

impl FontEngine {
    /// Returns the rasterized glyph for `ch`, rasterizing and caching it on demand.
    ///
    /// Resolution order: primary font, then each fallback in insertion order.
    /// If no font in the chain has an outline for `ch`, the engine tries the
    /// chain's replacement character (`U+FFFD`) and then `?`; if neither yields
    /// ink, a hollow replacement box sized to one cell is synthesized. Control
    /// characters always return `None`.
    ///
    /// The returned reference borrows the engine; see [`Self::MAX_CACHED_GLYPHS`]
    /// for the cache bound.
    pub fn glyph(&mut self, ch: char) -> Option<&RasterGlyph> {
        let code = ch as u32;
        if code < 128 {
            let byte = code as u8;
            if self.cache.get_ascii(byte).is_some() {
                return self.cache.get_ascii(byte).and_then(|slot| slot);
            }
            let resolved = if ch.is_control() {
                None
            } else {
                Some(resolve_single(
                    ch,
                    &self.fonts,
                    &mut self.shape_context,
                    &mut self.scale_context,
                    self.ppem,
                    self.metrics,
                ))
            };
            return self.cache.insert_ascii(byte, resolved);
        }
        let mut buffer = [0_u8; 4];
        let cluster: &str = ch.encode_utf8(&mut buffer);
        self.lookup(cluster)
    }

    /// Returns the rasterized glyph for a grapheme `cluster`.
    ///
    /// Multi-scalar clusters (combining marks, composed sequences, emoji ZWJ
    /// sequences, keycaps, flags) are shaped as a unit and composed into one
    /// coverage bitmap with an exact integer bounding box relative to the
    /// baseline origin. Single ASCII characters use the direct-indexed fast
    /// path. Control clusters and empty input return `None`.
    ///
    /// The input is bounded to 32 scalars / 128 UTF-8 bytes. The returned
    /// reference borrows the engine and remains valid until the next cache
    /// mutation or clear.
    pub fn glyph_cluster(&mut self, cluster: &str) -> Option<&RasterGlyph> {
        let bounded = bounded_cluster(cluster);
        if bounded.is_empty() {
            return None;
        }
        self.lookup(bounded)
    }

    fn lookup(&mut self, cluster: &str) -> Option<&RasterGlyph> {
        if self.cache.get(cluster).is_some() {
            return self.cache.get(cluster).and_then(|slot| slot);
        }
        let resolved = resolve_cluster(
            cluster,
            &self.fonts,
            &mut self.shape_context,
            &mut self.scale_context,
            self.ppem,
            self.metrics,
        );
        self.cache.insert(cluster, resolved)
    }
}
