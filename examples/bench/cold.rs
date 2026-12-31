// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cold cache rasterization measurements.

use std::hint::black_box;
use std::time::{Duration, Instant};

use super::config::CLUSTERS;
use fonts::FontEngine;

pub(super) fn run(engine: &mut FontEngine, ascii_chars: &[char], iterations: usize) -> bool {
    // Cold lookups: clear the cache through the public resize API, then fetch
    // the printable ASCII range once. Timed separately from the clear so the
    // number reflects metric recomputation plus fresh rasterization.
    let rounds = (iterations / ascii_chars.len().max(1)).clamp(1, 20_000);
    let mut clear_time = Duration::ZERO;
    let mut fetch_time = Duration::ZERO;
    let mut checksum = 0_usize;
    for _ in 0..rounds {
        let started = Instant::now();
        if let Err(error) = engine.set_px_size(16.0) {
            eprintln!("resize failed: {error}");
            return false;
        }
        clear_time += started.elapsed();
        let started = Instant::now();
        for &ch in ascii_chars {
            if let Some(glyph) = engine.glyph(ch) {
                checksum = checksum.wrapping_add(glyph.coverage.len());
            }
        }
        fetch_time += started.elapsed();
    }
    black_box(checksum);
    println!(
        "set_px_size(16.0) x{rounds}: {:.3} us/call",
        clear_time.as_secs_f64() * 1e6 / rounds as f64
    );
    let fetches = rounds * ascii_chars.len();
    println!(
        "cold ASCII rasterization x{fetches}: {:.1} ns/glyph ({checksum} byte-checksum)",
        fetch_time.as_secs_f64() * 1e9 / fetches as f64
    );

    let cluster_rounds = rounds.min(2_000);
    let mut cluster_time = Duration::ZERO;
    let mut cluster_checksum = 0_usize;
    for _ in 0..cluster_rounds {
        if let Err(error) = engine.set_px_size(16.0) {
            eprintln!("resize failed: {error}");
            return false;
        }
        let started = Instant::now();
        for &cluster in CLUSTERS {
            if let Some(glyph) = engine.glyph_cluster(cluster) {
                cluster_checksum = cluster_checksum.wrapping_add(glyph.coverage.len());
            }
        }
        cluster_time += started.elapsed();
    }
    black_box(cluster_checksum);
    println!(
        "cold cluster shaping x{}: {:.1} ns/cluster ({cluster_checksum} byte-checksum)",
        cluster_rounds * CLUSTERS.len(),
        cluster_time.as_secs_f64() * 1e9 / (cluster_rounds * CLUSTERS.len()).max(1) as f64
    );
    true
}
