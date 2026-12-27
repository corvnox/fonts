# fonts — requisitos

[English](../en/04-requirements.md) | Español

## Requisitos funcionales

- Descubrir fuentes TTF/OTF/TTC en `/usr/share/fonts`,
  `/usr/local/share/fonts`, `$HOME/.local/share/fonts`, `$HOME/.fonts` con
  profundidad, entradas visitadas, archivos recolectados y candidatos acotados.
- Ordenar primero caras monoespaciadas regulares para terminales y sans
  regulares para cromo de UI; soportar ruta explícita y preferencia de familia.
- Proveer métricas enteras de celda y colocación de línea base para rejillas de
  terminal: en monoespaciadas `cell_width >= avance máximo del glifo`;
  `cell_height >= ascenso + descenso + interlineado`.
- Formar clústeres multi-escalares como una unidad (marcas combinantes,
  composición, secuencias emoji ZWJ/keycap/bandera) y rasterizar cobertura
  gris nítida con hinting a tamaños pequeños sin recortar la tinta del glifo.
- Resolver clústeres faltantes de forma determinista (`U+FFFD`, `?`, caja
  hueca); controles y clústeres vacíos devuelven `None`.
- Exponer API de clústeres (`glyph_cluster`, `graphemes`) y hacer que
  `GlyphSource::glyph_for` use el clúster completo.
- Soportar selección por archivo y familia para el host de ventana, cayendo al
  descubrimiento del sistema en ejecución.

## Requisitos no funcionales

- Rust seguro: `#![forbid(unsafe_code)]`, sin pánicos ante archivos de fuente o
  cadenas de clúster no confiables, aritmética y asignaciones acotadas.
- Recursos acotados: tamaño máximo 4096 px, archivo de fuente 64 MiB, mapa de
  glifo 32 MiB, clúster 32 escalares / 128 bytes / 64 glifos, caché 4096
  clústeres, contextos de shaping/escalado y presupuestos de escaneo de familia.
- Métricas, colocación de glifos y rasterizado deterministas para una fuente,
  tamaño en píxeles y clúster dados.
- Dependencias mínimas: solo `swash`; adaptador opcional local `corvnox-render`.
- API pública documentada; `missing_docs` activo; docs EN/ES en paridad.

## No-objetivos

- Diseño de línea completo, reordenamiento bidi de párrafos, mapeo de ligaduras
  entre celdas, política de ancho de terminal o salida RGBA de emoji de color
  (solo cobertura alfa; glifos solo de color caen por cadena/caja).
- Integración Fontconfig/CoreText/DirectWrite o recarga en caliente de fuentes.
- Pintar píxeles en superficies; eso pertenece a `corvnox-render` y al host.

## Cobertura y huecos

- Cubierto por pruebas unitarias y de integración: descubrimiento/filtrado de
  familia, invariantes de métricas, composición/caché/límites de clúster,
  comportamiento de reemplazo, errores tipados, adaptador de renderer; las
  pruebas se saltan limpiamente si no hay fuentes del sistema.
- Hueco: no se incluyen píxeles dorados con fuente de referencia en este repo;
  el determinismo de píxeles se verifica con la fuente descubierta y la versión
  fijada de swash. Glifos de color, recarga de fuentes y ejes variables quedan
  como trabajo futuro.

## Licencia

- Código: `GPL-3.0-or-later`; docs `CC-BY-SA-4.0`; fragmentos heredan licencia de código.
