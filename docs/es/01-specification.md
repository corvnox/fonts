# fonts — especificación

[English](../en/01-specification.md) | Español

## Diseño RFMT

- `src/lib.rs` — solo cableado de módulos y re-exportaciones públicas; `#![forbid(unsafe_code)]`.
- `src/engine/{mod,state,construct,lifecycle,glyph,accessors}.rs` — estado del
  motor, constructores (`system`, `system_ui`, `from_file`, `from_family`,
  `with_fallback`), ciclo de redimensionado/fallback, búsqueda en caché, accesos.
- `src/discovery/{mod,walk,ranking,family,tests}.rs` — recorrido acotado de
  directorios, orden de candidatos, filtrado de familia por archivo/nombres.
- `src/shape/{mod,cluster,fallback,graphemes,tests}.rs` — límites de clúster,
  detección de script y dirección, selección de fuente con mapeo completo,
  shaping con swash e iteración de grafemas para texto de UI.
- `src/raster/{mod,glyph,rasterize,compose,marks,tests}.rs` — `RasterGlyph`,
  rasterizado alfa con hinting, composición de clúster, recentrado de marcas,
  caja sintética de reemplazo.
- `src/cache/{mod,glyph_cache}.rs` — tabla ASCII acotada más mapa de clústeres.
- `src/metrics.rs`, `src/load.rs`, `src/error.rs`, `src/render.rs` — métricas,
  carga/validación acotadas, errores tipados, adaptador opcional `corvnox_render`.

## API pública

- `FontEngine::{system, system_ui, from_file, from_family, with_fallback}`
- `FontEngine::{glyph, glyph_cluster}` -> `Option<&RasterGlyph>`
- `FontEngine::{set_px_size, with_px_size, add_fallback_file}`
- `FontEngine::{metrics, px_size, cell_width, cell_height, primary_path,
  fallback_count, cached_glyph_count}`; `MAX_CACHED_GLYPHS`
- `family_candidates(family) -> Vec<PathBuf>`; `graphemes(text) -> Graphemes`
- `FontMetrics { cell_width, cell_height, ascent, descent, line_gap, px_size }`
- `RasterGlyph { width, height, left, top, advance, coverage }` y
  `is_empty`/`coverage_at`
- `FontError::{NoFontsFound, Io, InvalidFont, InvalidSize}`
- `MAX_PX_SIZE`, `MAX_FONT_BYTES`
- Con la feature `render`: `FontEngine::glyph_metrics` y `GlyphSource`

## Contratos

- **Convención de coordenadas**: `left`/`top` son desplazamientos enteros en
  píxeles desde el origen de la línea base (y hacia abajo) hasta la esquina
  superior izquierda del mapa; componer el píxel `(gx, gy)` en
  `(cell_x + left + gx, cell_y + ascent + top + gy)`.
- **Métricas**: `px_size` es el tamaño em de la fuente en píxeles (usado como
  ppem). En monoespaciadas `cell_width = ceil(avance máximo)`; `cell_height >=
  ascenso + descenso + interlineado`. `glyph_metrics()` mapea la línea base a
  `ascent`. Los constructores de sistema cargan una cadena de fallback acotada
  (Nerd Fonts, CJK/japonés/chino, símbolos, emoji, sans) para glifos ausentes;
  se selecciona una familia CJK regular antes de cargar más fallbacks.
- **Clústeres**: la entrada se acota a 32 escalares / 128 bytes y 64 glifos con
  forma. Solo se forman clústeres con mapeo completo; los incompletos caen a
  `U+FFFD`, `?`, luego la caja hueca de una celda. Controles y vacío dan `None`.
- **Rasterizado**: escalador `swash` con hinting y cobertura `Format::Alpha`;
  la colocación sale de los límites enteros del rasterizador; sin recorte de
  celda. Un glifo individual se limita a 32 MiB de cobertura.
- **Caché**: 4096 clústeres compartidos entre tabla ASCII y mapa de clústeres;
  la caché se limpia al desbordar, redimensionar o cambiar fallbacks. Los
  contextos de shaping/escalado guardan 16/64 entradas.
- **Determinismo y seguridad**: sin pánicos ante entrada no confiable,
  aritmética y asignaciones acotadas, sin `unsafe`, tipos públicos `Send + Sync`.
