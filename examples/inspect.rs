// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Prints the discovered system font, its cell metrics, and sample glyph stats.
//!
//! Run with: `cargo run --example inspect -- [px_size]`

use std::env;
use std::process::ExitCode;

use fonts::FontEngine;

fn main() -> ExitCode {
    let px_size = env::args()
        .nth(1)
        .and_then(|arg| arg.parse::<f32>().ok())
        .unwrap_or(16.0);
    let mut engine = match FontEngine::system(px_size) {
        Ok(engine) => engine,
        Err(error) => {
            eprintln!("font error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let metrics = engine.metrics();
    println!("primary: {}", engine.primary_path().display());
    println!(
        "px {}, cell {}x{}, ascent {}, descent {}, line gap {}",
        engine.px_size(),
        metrics.cell_width,
        metrics.cell_height,
        metrics.ascent,
        metrics.descent,
        metrics.line_gap
    );
    for ch in ['A', 'g', 'M', ' ', '@', '\u{2500}', '\u{10FFFD}'] {
        if let Some(glyph) = engine.glyph(ch) {
            let ink = glyph.coverage.iter().filter(|&&pixel| pixel > 0).count();
            println!(
                "U+{:04X} {ch:?}: {}x{} at ({}, {}), advance {:.2}, ink {ink} px",
                ch as u32, glyph.width, glyph.height, glyph.left, glyph.top, glyph.advance
            );
        } else {
            println!("U+{:04X} {ch:?}: none", ch as u32);
        }
    }
    for cluster in ["e\u{0301}", "a\u{0308}\u{0301}", "🇦🇷"] {
        match engine.glyph_cluster(cluster) {
            Some(glyph) => {
                let ink = glyph.coverage.iter().filter(|&&pixel| pixel > 0).count();
                println!(
                    "cluster {cluster:?}: {}x{} at ({}, {}), advance {:.2}, ink {ink} px",
                    glyph.width, glyph.height, glyph.left, glyph.top, glyph.advance
                );
            }
            None => println!("cluster {cluster:?}: none"),
        }
    }
    println!("cached glyphs: {}", engine.cached_glyph_count());
    ExitCode::SUCCESS
}
