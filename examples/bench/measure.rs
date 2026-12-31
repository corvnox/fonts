// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Timing and throughput reporting helpers.

use std::hint::black_box;
use std::time::{Duration, Instant};

pub(super) fn measure(mut run: impl FnMut() -> usize, iterations: usize) -> (Duration, usize) {
    let started = Instant::now();
    let checksum = run();
    let elapsed = started.elapsed();
    black_box(iterations);
    (elapsed, checksum)
}

pub(super) fn report(label: &str, elapsed: Duration, iterations: usize, checksum: usize) {
    let nanos = elapsed.as_secs_f64() * 1e9 / iterations as f64;
    let per_second = iterations as f64 / elapsed.as_secs_f64();
    println!(
        "{label} x{iterations}: {nanos:.1} ns/lookup ({per_second:.1} lookups/s, checksum {checksum})"
    );
}
