# fonts — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

Motor de fuentes del sistema para interfaces de terminal y cromo de ventana,
escrito en Rust seguro (`#![forbid(unsafe_code)]`). `fonts` posee descubrimiento
acotado, shaping por clústeres, rasterización en escala de grises con hinting,
métricas enteras de celda y mapas de cobertura en caché. No tiene framework de
UI, ni dependencia inversa del renderer, ni `unsafe`.

## Hito actual

- **Descubrimiento**: recorrido acotado por directorios estándar de fuentes;
  candidatos monoespaciados y sans para UI ordenados; `family_candidates`/
  `from_family` coinciden con nombres de archivo y de familia sin distinguir
  mayúsculas, con presupuestos de archivos y bytes.
- **Shaping y rasterizado**: shaping por clústeres con `swash 0.2.11` (marcas
  combinantes, composición NFC/NFD, secuencias emoji ZWJ/keycap/bandera,
  selección de script/dirección) y rasterizado `Format::Alpha` con hinting a
  tamaños en píxeles físicos.
- **Composición**: los glifos con forma se fusionan en un mapa de cobertura con
  límites enteros relativos a la línea base; las marcas combinantes que
  derivarían fuera de la tinta base se recentran sobre ella.
- **Métricas**: métricas enteras deterministas de celda; el ancho monoespaciado
  es el techo del avance máximo y el alto es `max(1, ascenso + descenso +
  interlineado)`.
- **Caché**: caché acotada de clústeres (4096 entradas) con ruta rápida ASCII
  indexada directamente y mapa de clústeres asignado de forma perezosa.
- **Adaptador de renderer**: `corvnox_render::GlyphSource` para `FontEngine` y
  el puente `WindowGlyphs`; `glyph_for(cluster)` usa el clúster completo.

## Mapa de documentación

1. [Especificación](01-specification.md) — diseño RFMT, API pública, contratos, límites.
2. [Compilación](02-build.md) — toolchain, dependencias, comandos, pruebas.
3. [Uso](03-usage.md) — ejemplos, convención de coordenadas, fallback, caché.
4. [Requisitos](04-requirements.md) — requisitos, no-objetivos, cobertura, huecos.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0`; los fragmentos heredan `GPL-3.0-or-later`.
