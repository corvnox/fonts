<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# fonts

System monospace font engine for terminal window UIs, written in safe Rust.

`fonts` discovers font files with `std::fs` only, loads the best monospace
candidate with [`ab_glyph`](https://crates.io/crates/ab_glyph), computes
deterministic integer cell metrics, and rasterizes glyphs on demand into cached
8-bit coverage bitmaps. It has no UI framework, no `fontdb`, no `cosmic-text`,
and no `unsafe` code (`#![forbid(unsafe_code)]`).

- Package: `fonts` `0.1.0` (library crate, repo `fonts`)
- Edition: 2024, MSRV / tested toolchain: Rust 1.100
- License: GPL-3.0-or-later
- Third-party runtime dependency: `ab_glyph = "0.2.33"` only (pulls
  `ab_glyph_rasterizer`, `ttf-parser`, `owned_ttf_parser`)
- Default `render` feature: adds the sibling path crate `corvnox-render` and
  implements its `GlyphSource` trait for `FontEngine`; build with
  `--no-default-features` for an ab_glyph-only crate

## Features

- **Discovery**: scans `/usr/share/fonts`, `/usr/local/share/fonts`,
  `$HOME/.local/share/fonts`, and `$HOME/.fonts` recursively for `.ttf`, `.otf`,
  and `.ttc` files. The walk is bounded (depth 8, 16 384 inspected entries,
  4 096 collected files, 512 ranked candidates), follows symlinked files and
  directories without loops, and never panics on unreadable paths.
- **Ranking**: preferred monospace filenames come first in this order:
  DejaVuSansMono, LiberationMono, NotoSansMono, JetBrainsMono, FiraCode, Hack,
  UbuntuMono, SourceCodePro, Inconsolata, CascadiaMono, Courier. Regular faces
  beat bold/italic/oblique/condensed variants, standalone TTF/OTF files beat
  `.ttc` collections, then names sort alphabetically. If no preferred face
  loads, any loadable font is used as a last resort. Collections are read from
  face 0.
- **Metrics**: integer cell geometry from the primary font at a fixed pixel
  size; deterministic and always positive.
- **Glyphs**: lazy rasterization with a per-character cache, an ordered fallback
  chain, replacement-character resolution, and a synthesized hollow-box
  replacement when nothing else has ink.
- **Errors**: typed `FontError` with `Display` and `std::error::Error`.
- **Renderer adapter**: with the default `render` feature, `FontEngine`
  implements `corvnox_render::GlyphSource` (borrowed coverage bitmaps, no copy)
  and exposes `glyph_metrics()`.

## Public API

```rust
pub struct FontEngine { /* ... */ }

impl FontEngine {
    pub const MAX_CACHED_GLYPHS: usize = 4096;

    pub fn system(px_size: f32) -> Result<FontEngine, FontError>;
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
`corvnox_render::GlyphSource`: `metrics()` maps `FontMetrics` to
`GlyphMetrics` (baseline at `ascent`) and `glyph_for(cluster)` borrows the
cached `RasterGlyph` coverage without copying. Multi-scalar clusters use their
first scalar; missing glyphs follow `FontEngine::glyph` (fallback chain,
`U+FFFD`/`?`, then the one-cell hollow box); controls and empty clusters return
`None`.

## Usage

```toml
[dependencies]
fonts = { path = "../fonts" }
```

```rust
use fonts::{FontEngine, FontError};

fn main() -> Result<(), FontError> {
    // Discover and load the best system monospace font at 16 px.
    let mut engine = FontEngine::system(16.0)?;
    let metrics = engine.metrics();
    println!(
        "cell {}x{}, ascent {}, descent {}, line gap {}",
        metrics.cell_width, metrics.cell_height, metrics.ascent, metrics.descent, metrics.line_gap
    );

    // Rasterize 'A' on demand; the bitmap is cached for later calls.
    if let Some(glyph) = engine.glyph('A') {
        // Composite bitmap pixel (gx, gy) into a cell at (cell_x, cell_y):
        //   x = cell_x + glyph.left + gx
        //   y = cell_y + metrics.ascent + glyph.top + gy
        for gy in 0..glyph.height {
            for gx in 0..glyph.width {
                let alpha = glyph.coverage_at(gx, gy);
                let _ = (alpha, glyph.advance);
            }
        }
    }

    // Explicit primary + fallback chain (missing fallbacks are skipped).
    let primary = engine.primary_path().to_path_buf();
    let mut with_fallback =
        FontEngine::with_fallback(&primary, ["/usr/share/fonts/fallback.ttf"], 16.0)?;
    with_fallback.add_fallback_file(&primary)?;
    assert!(with_fallback.glyph('\u{10FFFD}').is_some());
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

`RasterGlyph::left` and `RasterGlyph::top` are pixel offsets from the **baseline
origin** (the pen position on the baseline) to the top-left corner of the
bitmap. X grows right and y grows down, so `top` is normally negative for
glyphs rising above the baseline.

Inside a terminal cell whose top-left corner is `(cell_x, cell_y)`, the baseline
is `metrics.ascent` pixels below the cell top. Bitmap pixel `(gx, gy)` is drawn
at:

```text
x = cell_x + glyph.left + gx
y = cell_y + metrics.ascent + glyph.top + gy
```

Fallback glyphs are rasterized at the same pixel size and share the baseline
origin, so they align with primary glyphs even when their own ascent differs.

`coverage` is a row-major, top-to-bottom `width * height` array of linear alpha
values (`0` transparent, `255` fully covered). Blank glyphs such as space have
`width == 0`, `height == 0`, empty `coverage`, and still report a positive
`advance` (the font's own pen advance in pixels).

## Metrics

Metrics come from the primary font at `px_size` (`ab_glyph::PxScale`):

- `cell_width`: rounded advance of the first mapped probe among `M`, `0`, `W`,
  space, `A`, `x`; falls back to `round(0.6 * px_size)`. Minimum `1`.
- `ascent`: rounded scaled ascent.
- `descent`: rounded magnitude of the scaled descent.
- `line_gap`: rounded scaled line gap, clamped at `0`.
- `cell_height`: `max(1, ascent + descent + line_gap)`.

All rounding uses `f32::round` on independently computed values, so results are
deterministic for a given font and pixel size.

## Missing glyph resolution

`FontEngine::glyph` resolves a character in this order:

1. Primary font, if it maps the character (`glyph_id != 0`) and rasterization
   succeeds.
2. Each fallback font in insertion order.
3. The chain's `U+FFFD` replacement character, then `?`, accepted only if the
   rasterized glyph has ink.
4. A synthesized hollow rectangle sized to one cell (`cell_width x cell_height`,
   `top = -ascent`, `advance = cell_width`).

Control characters (`char::is_control`) return `None`. Whitespace and other
mapped glyphs without an outline return an empty bitmap with their advance.

## Caching and limits

- Glyphs are cached by `char`; a second lookup returns a pointer to the same
  `RasterGlyph`. ASCII uses a direct-indexed table (no hashing) and other
  scalars use a lazily allocated `HashMap`.
- `FontEngine::MAX_CACHED_GLYPHS` (4096) bounds both tables together. When full,
  the cache is cleared before the next insertion. `add_fallback_file` and
  `set_px_size` / `with_px_size` also clear it so glyphs resolve with the new
  fallback or pixel size.
- `set_px_size` recomputes `FontMetrics` from the already parsed primary font
  and reuses all loaded fallbacks; no font file is read or re-parsed. Invalid
  sizes are rejected and leave the engine unchanged.
- Pixel sizes must be finite, `> 0`, and `<= MAX_PX_SIZE` (4096 px); otherwise
  constructors return `FontError::InvalidSize` before touching the filesystem.
- Font files larger than `MAX_FONT_BYTES` (64 MiB) are rejected as
  `FontError::InvalidFont` before parsing (and normally before reading, via a
  metadata size check).
- Single glyph bitmaps are capped at 32 MiB of coverage; oversized outlines are
  treated as unavailable so the chain can fall back.
- `FontEngine::system` reads at most 64 ranked candidates before giving up with
  `FontError::NoFontsFound`.
- `with_fallback` treats fallback entries as best-effort (unreadable or invalid
  files are skipped); primary font errors are returned. `add_fallback_file`
  returns the error and leaves the engine unchanged.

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
```

Unit tests cover ranking, extension matching, bounded discovery in a temporary
directory, size validation, error formatting, coverage accessors, the glyph
cache, and the synthetic replacement box without needing system fonts.
Integration tests use `FontEngine::system` and skip cleanly when no usable
system font is installed. The `inspect` example prints the discovered primary
font, cell metrics, and sample glyph statistics.

## License

GPL-3.0-or-later. See the SPDX headers in every source file.
