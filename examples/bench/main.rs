// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Deterministic glyph lookup/rasterization throughput benchmark (std::time only).
//!
//! Run with: `cargo run --release --example bench -- [iterations]`

mod app;
mod cached;
mod cold;
mod config;
mod measure;

fn main() -> std::process::ExitCode {
    app::run()
}
