// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded per-character glyph cache with fallback and replacement resolution.

use std::array;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use ab_glyph::{Font, FontArc};

use crate::metrics::FontMetrics;
use crate::raster::{RasterGlyph, rasterize_id, replacement_box};

/// Fallback characters tried, in order, when the font chain lacks a glyph.
const MISSING_REPLACEMENTS: [char; 2] = ['\u{FFFD}', '?'];

/// Number of single-byte ASCII slots with direct indexing (no hashing).
const ASCII_SLOTS: usize = 128;

/// `None` means "not cached", `Some(None)` caches a control character, and
/// `Some(Some(glyph))` caches a resolved glyph.
type CacheSlot = Option<Option<RasterGlyph>>;

/// Per-character glyph cache with a hard entry limit.
///
/// ASCII characters use a fixed direct-indexed table, so the common terminal
/// path avoids hashing and map probing. Other scalars use a `HashMap` that is
/// allocated lazily on first non-ASCII lookup. Both tables share one entry
/// budget and are cleared together when it is exceeded.
pub(crate) struct GlyphCache {
    ascii: Box<[CacheSlot; ASCII_SLOTS]>,
    glyphs: HashMap<char, Option<RasterGlyph>>,
    len: usize,
}

impl Default for GlyphCache {
    fn default() -> Self {
        Self {
            ascii: Box::new(array::from_fn(|_| None)),
            glyphs: HashMap::new(),
            len: 0,
        }
    }
}

impl GlyphCache {
    /// Maximum number of characters cached before the map is cleared.
    pub(crate) const MAX_GLYPHS: usize = 4096;

    /// Returns the cached glyph for `ch`, rasterizing and caching it on first use.
    ///
    /// Control characters cache as `None`. Printable characters always resolve
    /// to `Some`: the font chain, then `U+FFFD`/`?`, then a synthetic box.
    pub(crate) fn get(
        &mut self,
        ch: char,
        fonts: &[FontArc],
        metrics: FontMetrics,
        px_size: f32,
    ) -> Option<&RasterGlyph> {
        let code = ch as u32;
        if (code as usize) < ASCII_SLOTS {
            let index = code as usize;
            if self.ascii[index].is_none() {
                let resolved = resolve(ch, fonts, metrics, px_size);
                self.make_room();
                self.ascii[index] = Some(resolved);
                self.len += 1;
            }
            return self.ascii[index].as_ref().and_then(Option::as_ref);
        }
        if self.len >= Self::MAX_GLYPHS {
            if self.glyphs.contains_key(&ch) {
                return self.glyphs.get(&ch).and_then(Option::as_ref);
            }
            self.clear();
            let resolved = resolve(ch, fonts, metrics, px_size);
            let slot = self.glyphs.entry(ch).or_insert(resolved);
            self.len = 1;
            return slot.as_ref();
        }
        match self.glyphs.entry(ch) {
            Entry::Occupied(entry) => entry.into_mut().as_ref(),
            Entry::Vacant(entry) => {
                let resolved = resolve(ch, fonts, metrics, px_size);
                self.len += 1;
                entry.insert(resolved).as_ref()
            }
        }
    }

    /// Clears every table when the shared entry budget is exhausted.
    fn make_room(&mut self) {
        if self.len >= Self::MAX_GLYPHS {
            self.clear();
        }
    }

    /// Drops every cached entry, retaining internal map capacity for reuse.
    pub(crate) fn clear(&mut self) {
        for slot in self.ascii.iter_mut() {
            *slot = None;
        }
        self.glyphs.clear();
        self.len = 0;
    }

    /// Returns the number of cached characters.
    pub(crate) fn glyph_count(&self) -> usize {
        self.len
    }
}

/// Resolves `ch` through the font chain, replacement characters, or a tofu box.
fn resolve(ch: char, fonts: &[FontArc], metrics: FontMetrics, px_size: f32) -> Option<RasterGlyph> {
    if ch.is_control() {
        return None;
    }
    match rasterize_chain(fonts, ch, px_size) {
        Some(glyph) => Some(glyph),
        None => Some(missing_glyph(fonts, metrics, px_size)),
    }
}

fn rasterize_chain(fonts: &[FontArc], ch: char, px_size: f32) -> Option<RasterGlyph> {
    for font in fonts {
        let id = font.glyph_id(ch);
        if id.0 != 0 {
            return rasterize_id(font, id, px_size);
        }
    }
    None
}

fn missing_glyph(fonts: &[FontArc], metrics: FontMetrics, px_size: f32) -> RasterGlyph {
    for alt in MISSING_REPLACEMENTS {
        if let Some(glyph) = rasterize_chain(fonts, alt, px_size)
            && glyph.coverage.iter().any(|&coverage| coverage > 0)
        {
            return glyph;
        }
    }
    replacement_box(metrics.cell_width, metrics.cell_height, metrics.ascent)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metrics() -> FontMetrics {
        FontMetrics {
            cell_width: 8,
            cell_height: 16,
            ascent: 12,
            descent: 3,
            line_gap: 1,
            px_size: 16.0,
        }
    }

    #[test]
    fn empty_chain_synthesizes_a_box_for_printable_chars() {
        let glyph = resolve('A', &[], metrics(), 16.0).expect("replacement glyph");
        assert_eq!((glyph.width, glyph.height), (8, 16));
        assert_eq!((glyph.left, glyph.top), (0, -12));
        assert_eq!(glyph.advance, 8.0);
        assert_eq!(glyph.coverage.len(), 8 * 16);
        assert!(glyph.coverage.iter().any(|&coverage| coverage > 0));
    }

    #[test]
    fn control_characters_resolve_to_none() {
        assert!(resolve('\n', &[], metrics(), 16.0).is_none());
        assert!(resolve('\0', &[], metrics(), 16.0).is_none());
        assert!(resolve('\u{7f}', &[], metrics(), 16.0).is_none());
    }

    #[test]
    fn repeated_lookups_return_the_same_allocation() {
        let mut cache = GlyphCache::default();
        let first = cache.get('A', &[], metrics(), 16.0).expect("cached glyph");
        let first_pointer = first as *const RasterGlyph as usize;
        let second = cache.get('A', &[], metrics(), 16.0).expect("cached glyph");
        assert_eq!(second as *const RasterGlyph as usize, first_pointer);
        assert_eq!(cache.glyph_count(), 1);
        cache.clear();
        assert_eq!(cache.glyph_count(), 0);
    }

    #[test]
    fn ascii_and_non_ascii_share_the_bound() {
        let mut cache = GlyphCache::default();
        let _ = cache.get('A', &[], metrics(), 16.0);
        let _ = cache.get('Ω', &[], metrics(), 16.0);
        assert_eq!(cache.glyph_count(), 2);
        cache.clear();
        let _ = cache.get('Ω', &[], metrics(), 16.0);
        let _ = cache.get('A', &[], metrics(), 16.0);
        assert_eq!(cache.glyph_count(), 2);
        assert!(cache.get('A', &[], metrics(), 16.0).is_some());
        assert!(cache.get('Ω', &[], metrics(), 16.0).is_some());
    }

    #[test]
    fn ascii_and_control_caching_do_not_allocate_non_ascii_map() {
        let mut cache = GlyphCache::default();
        for ch in ['A', ' ', '\n', '\u{7f}'] {
            let _ = cache.get(ch, &[], metrics(), 16.0);
        }
        assert_eq!(cache.glyph_count(), 4);
        assert_eq!(cache.glyphs.len(), 0);
        assert_eq!(cache.glyphs.capacity(), 0);
    }

    #[test]
    fn cache_clears_when_full() {
        let mut cache = GlyphCache::default();
        for offset in 0..=GlyphCache::MAX_GLYPHS {
            let ch = char::from_u32(0xE000 + offset as u32).expect("valid scalar");
            let _ = cache.get(ch, &[], metrics(), 16.0);
        }
        assert!(cache.glyph_count() <= GlyphCache::MAX_GLYPHS);
        assert!(cache.glyph_count() > 0);
    }
}
