<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# fonts

System font engine for terminal and window chrome UIs, written in safe Rust
(`#![forbid(unsafe_code)]`).

`fonts` discovers font files with `std::fs` only, shapes grapheme clusters and
rasterizes hinted grayscale coverage with [`swash`](https://crates.io/crates/swash)
`0.2.11`, and computes deterministic integer cell metrics. It has no UI
framework, no `fontdb`/`cosmic-text`, and no `unsafe`.

- Package: `fonts` `0.1.0` (library crate, repo `fonts`)
- Edition: 2024, MSRV / tested toolchain: Rust 1.100
- License: GPL-3.0-or-later; `swash` is Apache-2.0 OR MIT
- Runtime dependency: `swash = "0.2.11"` (pulls `skrifa`, `read-fonts`, `yazi`,
  `zeno`, `font-types`, `bytemuck`)
- Default `render` feature: adds the sibling path crate `corvnox-render` and
  implements its `GlyphSource` trait for `FontEngine`; build with
  `--no-default-features` for a swash-only crate
- Documentation: [EN docs](docs/en/00-index.md) · [ES docs](docs/es/00-index.md)

## Features

- **Discovery**: scans `/usr/share/fonts`, `/usr/local/share/fonts`,
  `$HOME/.local/share/fonts`, and `$HOME/.fonts` recursively for `.ttf`, `.otf`,
  and `.ttc` files. The walk is bounded (depth 8, 16 384 inspected entries,
  4 096 collected files, 512 ranked candidates), follows symlinked files and
  directories without loops, and never panics on unreadable paths.
- **Ranking and family selection**: preferred monospace filenames come first
  (DejaVuSansMono, LiberationMono, NotoSansMono, JetBrainsMono, FiraCode, Hack,
  UbuntuMono, SourceCodePro, Inconsolata, CascadiaMono, Courier), regular faces
  beat bold/italic/condensed variants, and standalone TTF/OTF beat `.ttc`.
  `family_candidates` / `FontEngine::from_family` match filenames and embedded
  Family/TypographicFamily/Full names case-insensitively with separators
  ignored, probing at most 64 remaining files of up to 16 MiB each.
- **Shaping**: multi-scalar clusters (combining marks, NFC/NFD composition,
  emoji ZWJ/keycap/flag clusters) are shaped as one unit with script/direction
  detection and a complete-mapping font chain search. Cluster input is bounded
  to 32 scalars / 128 UTF-8 bytes and 64 shaped glyphs.
- **Rasterization**: `swash` scaler with hinting enabled and `Format::Alpha`
  coverage; placement uses exact integer rasterizer bounds; glyph ink is never
  clipped to the cell box. Shaped glyphs are composed into one `RasterGlyph`
  with integer union bounds; combining marks that would drift outside the base
  ink are re-centered over it.
- **Metrics**: `px_size` is the nominal ascent+descent height; effective ppem
  derives from the primary font's raw metrics to keep text sizes stable.
  Monospace `cell_width = ceil(max glyph advance)`; `cell_height = max(1,
  ascent + descent + line_gap)`.
- **Glyphs**: lazy rasterization with a bounded cluster cache, ordered fallback
  chain, `U+FFFD`/`?` replacement characters, and a synthesized hollow-box
  replacement when nothing else has ink.
- **Renderer adapter**: with the default `render` feature, `FontEngine`
  implements `corvnox_render::GlyphSource` (borrowed coverage bitmaps, no copy)
  and exposes `glyph_metrics()`; `glyph_for(cluster)` uses the full cluster.

## Public API

```rust
pub struct FontEngine { /* ... */ }

impl FontEngine {
    pub const MAX_CACHED_GLYPHS: usize = 4096;

    pub fn system(px_size: f32) -> Result<FontEngine, FontError>;
    pub fn system_ui(px_size: f32) -> Result<FontEngine, FontError>;
    pub fn from_family(family: &str, px_size: f32) -> Result<FontEngine, FontError>;
    pub fn from_file(path: &Path, px_size: f32) -> Result<FontEngine, FontError>;
    pub fn with_fallback<I, P>(primary: &Path, fallbacks: I, px_size: f32)
        -> Result<FontEngine, FontError>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>;

    pub fn set_px_size(&mut self, px_size: f32) -> Result<(), FontError>;
    pub fn with_px_size(self, px_size: f32) -> Result<FontEngine, FontError>;
    pub fn add_fallback_file(&mut self, path: &Path) -> Result<(), FontError>;
    pub fn glyph(&mut self, ch: char) -> Option<&RasterGlyph>;
    pub fn glyph_cluster(&mut self, cluster: &str) -> Option<&RasterGlyph>;

    #[cfg(feature = "render")]
    pub fn glyph_metrics(&self) -> corvnox_render::GlyphMetrics;

    pub fn metrics(&self) -> FontMetrics;
    pub fn px_size(&self) -> f32;
    pub fn cell_width(&self) -> u32;
    pub fn cell_height(&self) -> u32;
    pub fn primary_path(&self) -> &Path;
    pub fn fallback_count(&self) -> usize;
    pub fn cached_glyph_count(&self) -> usize;
}

pub fn family_candidates(family: &str) -> Vec<PathBuf>;
pub fn graphemes(text: &str) -> Graphemes<'_>;

pub struct FontMetrics {
    pub cell_width: u32,
    pub cell_height: u32,
    pub ascent: u32,
    pub descent: u32,
    pub line_gap: u32,
    pub px_size: f32,
}

pub struct RasterGlyph {
    pub width: u32,
    pub height: u32,
    pub left: i32,
    pub top: i32,
    pub advance: f32,
    pub coverage: Vec<u8>,
}

impl RasterGlyph {
    pub fn is_empty(&self) -> bool;
    pub fn coverage_at(&self, x: u32, y: u32) -> u8;
}

pub enum FontError {
    NoFontsFound,
    Io { path: PathBuf, source: std::io::Error },
    InvalidFont { path: PathBuf },
    InvalidSize { px_size: f32 },
}

pub const MAX_PX_SIZE: f32 = 4096.0;
pub const MAX_FONT_BYTES: u64 = 64 * 1024 * 1024;
```

`FontEngine` and all public types are `Send + Sync`.

With the default `render` feature, `FontEngine` also implements
`corvnox_render::GlyphSource`: `metrics()` maps `FontMetrics` to `GlyphMetrics`
(baseline at `ascent`) and `glyph_for(cluster)` borrows the cached
`RasterGlyph` coverage without copying. Clusters are shaped with their full
scalar sequence; missing glyphs follow `glyph_cluster` (fallback chain,
`U+FFFD`/`?`, then the one-cell hollow box); controls and empty clusters return
`None`.

## Usage

```toml
[dependencies]
fonts = { path = "../fonts" }
```

```rust
use fonts::FontEngine;

fn main() -> Result<(), FontError> {
    // Discover and load the best system monospace font at 16 px nominal height.
    let mut engine = FontEngine::system(16.0)?;
    let metrics = engine.metrics();
    println!(
        "cell {}x{}, ascent {}, descent {}, line gap {}",
        metrics.cell_width, metrics.cell_height, metrics.ascent, metrics.descent, metrics.line_gap
    );

    // Shape a combining cluster and rasterize it as one cached bitmap.
    for cluster in fonts::graphemes("e\u{0301} A") {
        if let Some(glyph) = engine.glyph_cluster(cluster) {
            // Composite bitmap pixel (gx, gy) into a cell at (cell_x, cell_y):
            //   x = cell_x + glyph.left + gx
            //   y = cell_y + metrics.ascent + glyph.top + gy
            let _ = (glyph.width, glyph.height, glyph.advance, glyph.coverage_at(0, 0));
        }
    }

    // Explicit file, family preference, and fallback chain.
    let primary = engine.primary_path().to_path_buf();
    let explicit = FontEngine::from_file(&primary, 16.0)?;
    let _ = explicit.metrics();
    let _ = FontEngine::from_family("DejaVuSansMono", 16.0);
    let mut chained = FontEngine::with_fallback(&primary, ["/usr/share/fonts/fallback.ttf"], 16.0)?;
    chained.add_fallback_file(&primary)?;
    assert!(chained.glyph_cluster("e\u{0301}").is_some());
    Ok(())
}
```

In a Corvnox window, pass the engine straight to the software renderer:

```rust
use corvnox_render::{SoftwareRenderer, Theme};

fn render(terminal: &corvnox_kernel::Terminal, engine: &mut fonts::FontEngine)
    -> Result<corvnox_render::Surface, corvnox_render::RenderError>
{
    SoftwareRenderer::new(corvnox_render::CellMetrics::default())
        .render_with_glyphs(terminal, Theme::default(), engine)
}
```

## Coordinate convention

`RasterGlyph::left` and `top` are pixel offsets from the **baseline origin**
(the pen position on the baseline) to the top-left corner of the bitmap. X grows
right and y grows down, so `top` is normally negative for glyphs rising above
the baseline.

Inside a terminal cell whose top-left corner is `(cell_x, cell_y)`, the baseline
is `metrics.ascent` pixels below the cell top. Bitmap pixel `(gx, gy)` is drawn
at:

```text
x = cell_x + glyph.left + gx
y = cell_y + metrics.ascent + glyph.top + gy
```

Fallback glyphs and clustered glyphs share the same baseline origin. `coverage`
is a row-major, top-to-bottom `width * height` array of linear alpha values (`0`
transparent, `255` fully covered). Blank glyphs such as space have `width == 0`,
`height == 0`, empty `coverage`, and still report a positive `advance`.

## Metrics

Metrics come from the primary font's raw swash metrics at the requested
`px_size`, interpreted as nominal ascent+descent height:

- `cell_width`: monospace ceiling of the font's maximum glyph advance; for
  proportional faces the ceiling of a probe advance (`M`, `0`, `W`, space, `A`,
  `x`); falls back to `ceil(0.6 * px_size)`. Minimum `1`.
- `ascent`: rounded scaled ascent.
- `descent`: rounded scaled descent magnitude.
- `line_gap`: rounded scaled line gap, clamped at `0`.
- `cell_height`: `max(1, ascent + descent + line_gap)`.

All rounding is deterministic for a given font file and pixel size.

## Missing glyph resolution

`glyph_cluster` (and `glyph`) resolves a cluster in this order:

1. Primary font, if it maps the complete cluster and shapes without a
   missing-glyph (`id == 0`) result.
2. Each fallback font in insertion order.
3. The chain's `U+FFFD` replacement character, then `?`, accepted only if the
   rasterized glyph has ink.
4. A synthesized hollow rectangle sized to one cell (`cell_width x cell_height`,
   `top = -ascent`, `advance = cell_width`).

Control clusters and empty input return `None`. Whitespace and other mapped
clusters without an outline return an empty bitmap with their advance.

## Caching and limits

- Glyphs are cached by cluster; a second lookup returns a pointer to the same
  `RasterGlyph`. ASCII single characters use a direct-indexed table (no
  hashing); other clusters use a lazily allocated `HashMap`.
- `FontEngine::MAX_CACHED_GLYPHS` (4096) bounds both tables together. When full,
  the cache is cleared before the next insertion. `add_fallback_file` and
  `set_px_size` / `with_px_size` also clear it so glyphs resolve with the new
  fallback or pixel size.
- Cluster shaping is bounded to 32 scalars / 128 UTF-8 bytes and 64 shaped
  glyphs; swash shaping/scaling contexts hold 16/64 entries.
- `set_px_size` recomputes metrics from already loaded font bytes and reuses all
  loaded fallbacks; no font file is read or re-parsed.
- Pixel sizes must be finite, `> 0`, and `<= MAX_PX_SIZE` (4096 px); otherwise
  constructors return `FontError::InvalidSize` before touching the filesystem.
- Font files larger than `MAX_FONT_BYTES` (64 MiB) are rejected as
  `FontError::InvalidFont` before parsing (and normally before reading, via a
  metadata size check).
- Single glyph bitmaps are capped at 32 MiB of coverage; oversized outlines are
  treated as unavailable so the chain can fall back.
- `with_fallback` loads at most 64 fallback fonts and treats entries as
  best-effort (unreadable or invalid files are skipped); primary errors are
  returned. `add_fallback_file` returns the error and leaves the engine
  unchanged.
- `system`/`system_ui`/`from_family` read at most 64 ranked candidates before
  giving up with `FontError::NoFontsFound`.

## Error variants

| Variant | Meaning |
| --- | --- |
| `NoFontsFound` | No candidate in the standard directories could be loaded. |
| `Io { path, source }` | File could not be stat-ed or read, or is not a regular file. |
| `InvalidFont { path }` | File is not a valid TTF/OTF/TTC face 0, or exceeds `MAX_FONT_BYTES`. |
| `InvalidSize { px_size }` | Size is non-finite, non-positive, or exceeds `MAX_PX_SIZE`. |

## Testing

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --no-default-features
cargo run --example inspect -- 16
cargo run --release --example bench -- 200000
```

Unit and integration tests cover ranking, family matching, bounded discovery,
size validation, error formatting, metrics determinism and bounds, coverage
accessors, the cluster cache, cluster composition/mark placement, graphemes,
the synthetic replacement box, and the renderer adapter without hard-requiring
a specific font. Tests needing a system font skip cleanly when none is
installed. The `inspect` example prints the discovered primary font, cell
metrics, sample glyph/cluster statistics; the `bench` example reports lookup,
rasterization, resize, and cluster shaping costs using `std::time`.

## License

GPL-3.0-or-later. See the SPDX headers in every source file. Third-party
`swash`, `skrifa`, `read-fonts`, `yazi`, `zeno`, `font-types`, and `bytemuck`
are Apache-2.0 OR MIT; see `Cargo.lock`.
