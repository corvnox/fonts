# fonts — specification

English | [Español](../es/01-specification.md)

## RFMT layout

- `src/lib.rs` — module wiring and public re-exports only; `#![forbid(unsafe_code)]`.
- `src/engine/{mod,state,construct,lifecycle,glyph,accessors}.rs` — engine state,
  constructors (`system`, `system_ui`, `from_file`, `from_family`,
  `with_fallback`), resize/fallback lifecycle, cached cluster lookup, accessors.
- `src/discovery/{mod,walk,ranking,family,tests}.rs` — bounded directory walk,
  candidate ranking, family filtering by filename/embedded names.
- `src/shape/{mod,cluster,fallback,graphemes,tests}.rs` — cluster bounds, script
  and direction detection, complete-mapping font selection, swash shaping, and
  grapheme-cluster iteration for UI text.
- `src/raster/{mod,glyph,rasterize,compose,marks,tests}.rs` — `RasterGlyph`,
  hinted alpha rasterization, cluster bitmap composition, mark re-centering,
  synthetic replacement box.
- `src/cache/{mod,glyph_cache}.rs` — bounded ASCII table plus cluster map.
- `src/metrics.rs`, `src/load.rs`, `src/error.rs`, `src/render.rs` — metrics,
  bounded loading/validation, typed errors, optional `corvnox_render` adapter.

## Public API

- `FontEngine::{system, system_ui, from_file, from_family, with_fallback}`
- `FontEngine::{glyph, glyph_cluster}` -> `Option<&RasterGlyph>`
- `FontEngine::{set_px_size, with_px_size, add_fallback_file}`
- `FontEngine::{metrics, px_size, cell_width, cell_height, primary_path,
  fallback_count, cached_glyph_count}`; `MAX_CACHED_GLYPHS`
- `family_candidates(family) -> Vec<PathBuf>`; `graphemes(text) -> Graphemes`
- `FontMetrics { cell_width, cell_height, ascent, descent, line_gap, px_size }`
- `RasterGlyph { width, height, left, top, advance, coverage }` and
  `is_empty`/`coverage_at`
- `FontError::{NoFontsFound, Io, InvalidFont, InvalidSize}`
- `MAX_PX_SIZE`, `MAX_FONT_BYTES`
- With feature `render`: `FontEngine::glyph_metrics` and `GlyphSource`

## Contracts

- **Coordinate convention**: `left`/`top` are integer pixel offsets from the
  baseline origin (y down) to the bitmap top-left; composite pixel `(gx, gy)`
  at `(cell_x + left + gx, cell_y + ascent + top + gy)`.
- **Metrics**: `px_size` is the font em size in pixels (used as ppem).
  Monospace `cell_width = ceil(max advance)`; `cell_height >=
  ascent + descent + line_gap`. `glyph_metrics()` maps baseline to `ascent`.
  System constructors load a bounded automatic fallback chain (Nerd Fonts,
  CJK/Japanese/Chinese, symbols, emoji, sans) for missing glyphs; one regular
  CJK family is selected before loading additional fallbacks.
- **Clusters**: input is bounded to 32 scalars / 128 bytes and 64 shaped
  glyphs. Shapes are complete-mapping only; incomplete clusters fall back to
  `U+FFFD`, `?`, then the one-cell hollow box. Control and empty clusters
  return `None`.
- **Rasterization**: `swash` scaler with hinting enabled and `Format::Alpha`
  coverage; placement comes from rasterizer integer bounds; no cell clipping.
  Single glyphs are capped at 32 MiB coverage.
- **Caching**: 4096 cached clusters shared by ASCII and cluster tables; cache
  clears on overflow, resize, and fallback changes. Shaping/scaling contexts
  hold 16/64 entries.
- **Determinism and safety**: no panics on untrusted input, bounded arithmetic
  and allocations, no `unsafe`, `Send + Sync` public types.
