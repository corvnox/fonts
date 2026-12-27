# fonts — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

System font engine for terminal and window chrome UIs, written in safe Rust
(`#![forbid(unsafe_code)]`). `fonts` owns bounded discovery, cluster-aware
shaping, hinted grayscale rasterization, integer cell metrics, and cached glyph
coverage bitmaps. It has no UI framework, no renderer dependency direction
back-edge, and no `unsafe`.

## Current milestone

- **Discovery**: bounded walk over standard font directories; ranked
  monospace and proportional UI candidates; `family_candidates`/`from_family`
  matching filenames and embedded family names case-insensitively with file
  and byte budgets.
- **Shaping and rasterization**: `swash 0.2.11` cluster shaping (combining
  marks, NFC/NFD composition, emoji ZWJ/keycap/flag clusters, script/direction
  selection) and hinted `Format::Alpha` rasterization at physical pixel sizes.
- **Composition**: shaped glyphs are merged into one coverage bitmap with
  integer bounds relative to the baseline; combining marks that would drift
  outside the base ink are re-centered over it.
- **Metrics**: deterministic integer cell metrics; monospace cell width is the
  ceiling of the maximum glyph advance, cell height is
  `max(1, ascent + descent + line_gap)`.
- **Cache**: bounded cluster cache (4096 entries) with an ASCII direct-indexed
  fast path and lazily allocated cluster map.
- **Renderer adapter**: `corvnox_render::GlyphSource` for `FontEngine` and the
  window `WindowGlyphs` bridge; `glyph_for(cluster)` uses the full cluster.

## Documentation map

1. [Specification](01-specification.md) — RFMT layout, public API, contracts, limits.
2. [Build](02-build.md) — toolchain, dependencies, commands, tests.
3. [Usage](03-usage.md) — examples, coordinate convention, fallback, caching.
4. [Requirements](04-requirements.md) — requirements, non-goals, coverage, gaps.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0`; snippets inherit `GPL-3.0-or-later`.
