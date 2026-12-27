// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! System font engine for terminal window UIs: discovery, cluster-aware swash
//! shaping, hinted grayscale rasterization, and deterministic cell metrics.
//!
//! `fonts` discovers system font files with `std::fs` only, loads the best
//! candidate through `swash`, computes deterministic integer cell metrics, and
//! shapes/rasterizes grapheme clusters on demand into cached coverage bitmaps.
//!
//! # Example
//!
//! ```no_run
//! use fonts::FontEngine;
//!
//! fn main() -> Result<(), fonts::FontError> {
//!     let mut engine = FontEngine::system(16.0)?;
//!     let metrics = engine.metrics();
//!     println!("cell: {}x{}", metrics.cell_width, metrics.cell_height);
//!
//!     for cluster in fonts::graphemes("Hello, e\u{0301}") {
//!         if let Some(glyph) = engine.glyph_cluster(cluster) {
//!             // Composite bitmap pixel (gx, gy) at:
//!             //   x = cell_x + glyph.left + gx
//!             //   y = cell_y + metrics.ascent + glyph.top + gy
//!             println!(
//!                 "{cluster:?} is {}x{} at ({}, {}) with advance {}",
//!                 glyph.width, glyph.height, glyph.left, glyph.top, glyph.advance
//!             );
//!         }
//!     }
//!     Ok(())
//! }
//! ```
//!
//! # Coordinate convention
//!
//! [`RasterGlyph::left`] and [`RasterGlyph::top`] are pixel offsets from the
//! baseline origin (the pen position on the baseline) to the glyph bitmap's
//! top-left corner, with x growing right and y growing down. Inside a cell
//! whose top-left corner is `(cell_x, cell_y)`, the baseline sits at
//! `cell_y + metrics.ascent`, so bitmap pixel `(gx, gy)` lands at
//! `(cell_x + left + gx, cell_y + metrics.ascent + top + gy)`. Fallback
//! glyphs use the same baseline and pixel size, so they align with primary
//! glyphs even if their own ascent differs.
//!
//! # Missing glyphs
//!
//! [`FontEngine::glyph`] and [`FontEngine::glyph_cluster`] search the primary
//! font and then the loaded fallbacks. Multi-scalar clusters are shaped as a
//! unit (combining marks, composed sequences, emoji ZWJ/keycap/flag clusters)
//! and composed into one bitmap. When none maps the cluster to a drawable
//! outline, the chain's `U+FFFD` replacement character is tried, then `?`, and
//! finally a hollow box sized to one cell is synthesized. Control characters
//! return `None`.
//!
//! # Renderer adapter
//!
//! With the default `render` feature, [`FontEngine`] implements
//! `corvnox_render::GlyphSource` and exposes [`FontEngine::glyph_metrics`], so
//! it can be passed directly to `SoftwareRenderer::render_with_glyphs`. The
//! dependency points from `fonts` to `corvnox-render`, never the reverse.
//!
//! # Limits
//!
//! Pixel sizes must be finite, positive, and at most [`MAX_PX_SIZE`]; font
//! files larger than [`MAX_FONT_BYTES`] are rejected without being parsed. The
//! glyph cache holds at most [`FontEngine::MAX_CACHED_GLYPHS`] clusters;
//! cluster shaping is bounded to 32 scalars / 128 UTF-8 bytes and 64 glyphs.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod cache;
mod discovery;
mod engine;
mod error;
mod load;
mod metrics;
mod raster;
#[cfg(feature = "render")]
mod render;
mod shape;

pub use discovery::family_candidates;
pub use engine::FontEngine;
pub use error::FontError;
pub use load::{MAX_FONT_BYTES, MAX_PX_SIZE};
pub use metrics::FontMetrics;
pub use raster::RasterGlyph;
pub use shape::{Graphemes, graphemes};
