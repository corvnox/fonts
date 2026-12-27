// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Deterministic glyph lookup/rasterization throughput benchmark (std::time only).
//!
//! Run with: `cargo run --release --example bench -- [iterations]`

use std::env;
use std::hint::black_box;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use fonts::FontEngine;

const ASCII: std::ops::RangeInclusive<u8> = 0x20..=0x7e;
const MIXED: &[char] = &['A', 'g', '0', ' ', 'é', 'Ω', '─', '中', '\u{10FFFD}'];
const CLUSTERS: &[&str] = &["A", "e\u{0301}", "a\u{0308}\u{0301}", "Ω", "中", "─"];

fn measure(mut run: impl FnMut() -> usize, iterations: usize) -> (Duration, usize) {
    let started = Instant::now();
    let checksum = run();
    let elapsed = started.elapsed();
    black_box(iterations);
    (elapsed, checksum)
}

fn main() -> ExitCode {
    let iterations = env::args()
        .nth(1)
        .and_then(|arg| arg.parse::<usize>().ok())
        .unwrap_or(2_000_000);
    let mut engine = match FontEngine::system(16.0) {
        Ok(engine) => engine,
        Err(error) => {
            eprintln!("font error: {error}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "font: {} | px {} | cell {}x{}",
        engine.primary_path().display(),
        engine.px_size(),
        engine.cell_width(),
        engine.cell_height()
    );

    // Warm the cache with every benchmark character.
    for code in ASCII {
        let ch = char::from(code);
        let _ = engine.glyph(ch);
    }
    for &ch in MIXED {
        let _ = engine.glyph(ch);
    }
    for &cluster in CLUSTERS {
        let _ = engine.glyph_cluster(cluster);
    }
    println!(
        "warm cache: {} glyphs (max {})",
        engine.cached_glyph_count(),
        FontEngine::MAX_CACHED_GLYPHS
    );

    let ascii_chars: Vec<char> = ASCII.map(char::from).collect();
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
            return ExitCode::FAILURE;
        }
        clear_time += started.elapsed();
        let started = Instant::now();
        for &ch in &ascii_chars {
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
            return ExitCode::FAILURE;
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

    ExitCode::SUCCESS
}

fn report(label: &str, elapsed: Duration, iterations: usize, checksum: usize) {
    let nanos = elapsed.as_secs_f64() * 1e9 / iterations as f64;
    let per_second = iterations as f64 / elapsed.as_secs_f64();
    println!(
        "{label} x{iterations}: {nanos:.1} ns/lookup ({per_second:.1} lookups/s, checksum {checksum})"
    );
}
