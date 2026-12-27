# fonts — usage

English | [Español](../es/03-usage.md)

## Dependency

```toml
[dependencies]
fonts = { path = "../fonts" }
```

## Basic use

```rust
use fonts::FontEngine;

fn main() -> Result<(), fonts::FontError> {
    let mut engine = FontEngine::system(16.0)?;
    let metrics = engine.metrics();
    println!("cell {}x{} ascent {}", metrics.cell_width, metrics.cell_height, metrics.ascent);

    for cluster in fonts::graphemes("Hello, e\u{0301}") {
        if let Some(glyph) = engine.glyph_cluster(cluster) {
            // x = cell_x + glyph.left + gx
            // y = cell_y + metrics.ascent + glyph.top + gy
            println!("{cluster:?}: {}x{} at ({}, {}) advance {}",
                glyph.width, glyph.height, glyph.left, glyph.top, glyph.advance);
        }
    }
    Ok(())
}
```

## Font selection

- `FontEngine::system(px)` or `FontEngine::system_ui(px)` for ranked system
  monospace/UI candidates.
- `FontEngine::from_file(path, px)` for an explicit TTF/OTF/TTC file (face 0).
- `FontEngine::from_family("JetBrains Mono", px)` or
  `fonts::family_candidates("jetbrainsmono")` for case-insensitive filename and
  embedded family matching; fall back to `system(px)` when unmatched.
- `FontEngine::with_fallback(primary, fallbacks, px)` and
  `add_fallback_file(path)` build an ordered fallback chain.

In the Corvnox window config, `[font]` accepts `size`, `use_system`, optional
`family`, and optional `path`. Runtime order is path, family, then system
discovery; invalid or unmatched values fall back without error.

## Coordinate convention

`RasterGlyph::left` and `top` are integer offsets from the baseline origin to
the bitmap's top-left corner, x right and y down (`top` is normally negative).
Inside a cell at `(cell_x, cell_y)` draw bitmap pixel `(gx, gy)` at
`(cell_x + left + gx, cell_y + ascent + top + gy)`.

`coverage` is row-major alpha (`0` transparent, `255` opaque). Blank glyphs such
as space have `width == 0`, `height == 0`, empty coverage, and a positive
advance. Fallback glyphs share the same baseline.

## Missing glyphs and caching

`glyph()` and `glyph_cluster()` search primary then fallbacks; when no font
maps the full cluster, they try `U+FFFD`, then `?`, with ink, then synthesize a
hollow cell box. Controls and empty input return `None`.

Glyphs are cached by cluster: ASCII uses a direct-indexed table, other clusters
use a lazily allocated map; 4096 entries total before clearing. Resizing and
adding fallbacks clear the cache. Input clusters are bounded to 32 scalars /
128 bytes; single glyphs to 32 MiB coverage.

## License

- Code: `GPL-3.0-or-later`; docs `CC-BY-SA-4.0`; snippets inherit code license.
