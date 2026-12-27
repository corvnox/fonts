# fonts — requirements

English | [Español](../es/04-requirements.md)

## Functional requirements

- Discover TTF/OTF/TTC fonts under `/usr/share/fonts`,
  `/usr/local/share/fonts`, `$HOME/.local/share/fonts`, `$HOME/.fonts` with
  bounded depth, visited entries, collected files, and ranked candidates.
- Rank regular monospace faces first for terminals and regular sans faces
  first for UI chrome; support explicit path and family preference.
- Provide integer cell metrics and baseline placement for terminal grids:
  monospace `cell_width >= max glyph advance`; `cell_height >=
  ascent + descent + line_gap`.
- Shape multi-scalar clusters as a unit (combining marks, composition, emoji
  ZWJ/keycap/flag sequences) and rasterize hinted crisp grayscale coverage at
  small pixel sizes without clipping glyph ink.
- Resolve missing clusters deterministically (`U+FFFD`, `?`, hollow box);
  controls and empty clusters return `None`.
- Expose a cluster API (`glyph_cluster`, `graphemes`) and make
  `GlyphSource::glyph_for` use the complete cluster.
- Support explicit file and family selection for the window host, falling back
  to system discovery at runtime.

## Non-functional requirements

- Safe Rust: `#![forbid(unsafe_code)]`, no panics on untrusted font files or
  cluster strings, checked arithmetic and bounded allocations.
- Bounded resources: max pixel size 4096, font file 64 MiB, glyph bitmap
  32 MiB, cluster 32 scalars / 128 bytes / 64 shaped glyphs, cache 4096
  clusters, bounded shaping/scaling contexts and family-name scan budgets.
- Deterministic metrics, glyph placement, and raster output for a given font,
  pixel size, and cluster.
- Minimal dependencies: `swash` only; optional local `corvnox-render` adapter.
- Public API documented; `missing_docs` enabled; EN/ES docs in parity.

## Non-goals

- Full line layout, bidi paragraph reordering, ligature-to-cell mapping across
  cells, terminal width policy, or color emoji RGBA output (coverage alpha
  only; unsupported color-only glyphs fall back through the chain/box).
- Fontconfig/CoreText/DirectWrite integration or hot-installing font caches.
- Rendering pixels into surfaces; that belongs to `corvnox-render` and the
  window host.

## Coverage and gaps

- Covered by unit and integration tests: discovery/family filtering, metrics
  invariants, cluster composition/caching/bounds, replacement behavior, typed
  errors, renderer adapter; tests skip cleanly when no system font exists.
- Gap: bundled reference font golden pixels are not shipped in this repo;
  pixel determinism is verified against the host's discovered font and pinned
  swash version. Color glyphs, font hot-reload, and variable-font axes beyond
  defaults remain future work.

## License

- Code: `GPL-3.0-or-later`; docs `CC-BY-SA-4.0`; snippets inherit code license.
