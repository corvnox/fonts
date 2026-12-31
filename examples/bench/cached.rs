// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cached lookup throughput measurements.

use std::hint::black_box;

use super::config::{CLUSTERS, MIXED};
use super::measure::{measure, report};
use fonts::FontEngine;

pub(super) fn run(engine: &mut FontEngine, ascii_chars: &[char], iterations: usize) {
    let (elapsed, checksum) = measure(
        || {
            let mut sum = 0_usize;
            for index in 0..iterations {
                let ch = ascii_chars[index % ascii_chars.len()];
                if let Some(glyph) = engine.glyph(ch) {
                    sum = sum.wrapping_add(glyph.coverage.len());
                }
            }
            black_box(sum);
            sum
        },
        iterations,
    );
    report("cached ASCII lookup", elapsed, iterations, checksum);

    let (elapsed, checksum) = measure(
        || {
            let mut sum = 0_usize;
            for index in 0..iterations {
                let ch = MIXED[index % MIXED.len()];
                if let Some(glyph) = engine.glyph(ch) {
                    sum = sum.wrapping_add(glyph.coverage.len());
                }
            }
            black_box(sum);
            sum
        },
        iterations,
    );
    report("cached mixed lookup", elapsed, iterations, checksum);

    let (elapsed, checksum) = measure(
        || {
            let mut sum = 0_usize;
            for index in 0..iterations {
                let cluster = CLUSTERS[index % CLUSTERS.len()];
                if let Some(glyph) = engine.glyph_cluster(cluster) {
                    sum = sum.wrapping_add(glyph.coverage.len());
                }
            }
            black_box(sum);
            sum
        },
        iterations,
    );
    report("cached cluster lookup", elapsed, iterations, checksum);
}
