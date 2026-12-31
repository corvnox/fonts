// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Benchmark driver: argument parsing, cache warming, and phase dispatch.

use std::env;
use std::process::ExitCode;

use super::config::{ASCII, CLUSTERS, MIXED};
use super::{cached, cold};
use fonts::FontEngine;

pub(super) fn run() -> ExitCode {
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
    cached::run(&mut engine, &ascii_chars, iterations);
    if !cold::run(&mut engine, &ascii_chars, iterations) {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
