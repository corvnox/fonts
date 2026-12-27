# fonts — uso

[English](../en/03-usage.md) | Español

## Dependencia

```toml
[dependencies]
fonts = { path = "../fonts" }
```

## Uso básico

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

## Selección de fuente

- `FontEngine::system(px)` o `FontEngine::system_ui(px)` para candidatos del
  sistema monoespaciados/UI ordenados.
- `FontEngine::from_file(path, px)` para un archivo TTF/OTF/TTC explícito (face 0).
- `FontEngine::from_family("JetBrains Mono", px)` o
  `fonts::family_candidates("jetbrainsmono")` para coincidencia sin distinguir
  mayúsculas por archivo y familia embebida; caer a `system(px)` si no coincide.
- `FontEngine::with_fallback(primary, fallbacks, px)` y
  `add_fallback_file(path)` construyen una cadena ordenada de fallbacks.

En la configuración de la ventana Corvnox, `[font]` acepta `size`, `use_system`,
`family` opcional y `path` opcional. El orden en ejecución es ruta, familia,
luego descubrimiento del sistema; valores inválidos o sin coincidencia caen al
sistema sin error.

## Convención de coordenadas

`RasterGlyph::left` y `top` son desplazamientos enteros desde el origen de la
línea base hasta la esquina superior izquierda del mapa, x a la derecha e y
hacia abajo (`top` suele ser negativo). Dentro de una celda en `(cell_x,
cell_y)` dibujar el píxel `(gx, gy)` en
`(cell_x + left + gx, cell_y + ascent + top + gy)`.

`coverage` es alfa en orden de filas (`0` transparente, `255` opaco). Los
glifos vacíos como el espacio tienen `width == 0`, `height == 0`, cobertura
vacía y avance positivo. Los glifos de fallback comparten la misma línea base.

## Glifos faltantes y caché

`glyph()` y `glyph_cluster()` buscan en primaria y fallbacks; si ninguna fuente
mapea el clúster completo prueban `U+FFFD`, luego `?`, con tinta, y por último
sintetizan una caja hueca de celda. Controles y entrada vacía devuelven `None`.

Los glifos se cachean por clúster: ASCII usa una tabla indexada directamente,
otros clústeres usan un mapa asignado de forma perezosa; 4096 entradas en total
antes de limpiar. Redimensionar y añadir fallbacks limpian la caché. Los
clústeres de entrada se acotan a 32 escalares / 128 bytes; un glifo individual a
32 MiB de cobertura.

## Licencia

- Código: `GPL-3.0-or-later`; docs `CC-BY-SA-4.0`; fragmentos heredan licencia de código.
