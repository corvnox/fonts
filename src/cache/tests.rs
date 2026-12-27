// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for cache storage bounds, ASCII fast path, and control caching.

use super::GlyphCache;
use crate::raster::RasterGlyph;

fn glyph(mark: u8) -> Option<RasterGlyph> {
    Some(RasterGlyph {
        width: 1,
        height: 1,
        left: 0,
        top: 0,
        advance: 1.0,
        coverage: vec![mark],
    })
}

#[test]
fn repeated_lookups_return_the_same_allocation() {
    let mut cache = GlyphCache::default();
    assert!(cache.get("A").is_none());
    let first = cache.insert("A", glyph(1)).expect("cached glyph");
    let first_pointer = first as *const RasterGlyph as usize;
    let second = cache.get("A").flatten().expect("cached glyph");
    assert_eq!(second as *const RasterGlyph as usize, first_pointer);
    assert_eq!(cache.glyph_count(), 1);
    cache.clear();
    assert_eq!(cache.glyph_count(), 0);
    assert!(cache.get("A").is_none());
}

#[test]
fn control_none_is_distinct_from_absent() {
    let mut cache = GlyphCache::default();
    assert!(cache.get("\n").is_none());
    assert!(cache.insert("\n", None).is_none());
    assert!(matches!(cache.get("\n"), Some(None)));
    assert_eq!(cache.glyph_count(), 1);
}

#[test]
fn ascii_and_clusters_share_the_bound() {
    let mut cache = GlyphCache::default();
    let _ = cache.insert("A", glyph(1));
    let _ = cache.insert("e\u{0301}", glyph(2));
    assert_eq!(cache.glyph_count(), 2);
    assert!(cache.get("e\u{0301}").flatten().is_some());
    cache.clear();
    assert_eq!(cache.glyph_count(), 0);
}

#[test]
fn ascii_and_controls_do_not_allocate_cluster_map() {
    let mut cache = GlyphCache::default();
    for key in ["A", " ", "\n", "\u{7f}"] {
        let _ = cache.insert(key, glyph(1));
    }
    assert_eq!(cache.glyph_count(), 4);
    assert_eq!(cache.cluster_map_len(), 0);
    assert_eq!(cache.cluster_map_capacity(), 0);
}

#[test]
fn cache_clears_when_full() {
    let mut cache = GlyphCache::default();
    for offset in 0..=GlyphCache::MAX_GLYPHS {
        let key = format!("c{offset}");
        let _ = cache.insert(&key, glyph(1));
    }
    assert!(cache.glyph_count() <= GlyphCache::MAX_GLYPHS);
    assert!(cache.glyph_count() > 0);
}

#[test]
fn ascii_byte_helpers_match_string_lookup() {
    let mut cache = GlyphCache::default();
    assert!(cache.get_ascii(b'A').is_none());
    assert!(cache.insert_ascii(b'A', glyph(7)).is_some());
    assert!(cache.get_ascii(b'A').flatten().is_some());
    assert!(cache.get("A").flatten().is_some());
    assert!(cache.insert_ascii(255, glyph(1)).is_none());
}
