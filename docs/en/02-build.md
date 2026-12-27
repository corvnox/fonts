# fonts — build

English | [Español](../es/02-build.md)

## Toolchain

- Edition: 2024
- MSRV / tested toolchain: Rust 1.100 (`rustc 1.100.0`)
- Package: `fonts` 0.1.0 (single-crate library, no workspace)

## Dependencies

- `swash = "0.2.11"` — shaping, hinted scaling, alpha rasterization, Unicode
  cluster segmentation (pulls `skrifa`, `read-fonts`, `yazi`, `zeno`,
  `font-types`, `bytemuck`; Apache-2.0 OR MIT).
- Optional default feature `render`: sibling path crate `corvnox-render`
  (glyph source trait adapter); build with `--no-default-features` for a
  swash-only crate.
- No `unsafe` (`#![forbid(unsafe_code)]`), no font database crate, no network.

## Commands

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --no-default-features
cargo run --example inspect -- 16
cargo run --release --example bench -- 200000
```

## Tests

- Unit tests: discovery ranking/family matching/bounded walking, load size
  validation, metrics rounding, cache bounds, grapheme segmentation, coverage
  accessors and synthetic replacement box.
- Integration tests: `tests/engine.rs` (discovery, metrics determinism,
  caching, resize, replacement), `tests/errors.rs` (typed I/O and invalid font
  paths), `tests/clusters.rs` (combining/multi-mark composition, cluster cache
  and bounds, family selection), `tests/metrics.rs` (metric invariants and
  raster bounds), `tests/render_adapter.rs` (borrowed glyph contract).
- Tests needing system fonts skip cleanly with `NoFontsFound`.

## Release checks

Run `cargo doc --no-deps` (missing docs are warnings), verify both feature
configurations, and keep `Cargo.lock` committed for reproducible builds.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0`; snippets inherit `GPL-3.0-or-later`.
