# fonts — compilación

[English](../en/02-build.md) | Español

## Toolchain

- Edición: 2024
- MSRV / toolchain probado: Rust 1.100 (`rustc 1.100.0`)
- Paquete: `fonts` 0.1.0 (librería de un solo crate, sin workspace)

## Dependencias

- `swash = "0.2.11"` — shaping, escalado con hinting, rasterizado alfa y
  segmentación Unicode de clústeres (trae `skrifa`, `read-fonts`, `yazi`, `zeno`,
  `font-types`, `bytemuck`; Apache-2.0 OR MIT).
- Feature por defecto opcional `render`: crate hermano por ruta `corvnox-render`
  (adaptador del trait de fuente de glifos); compilar con `--no-default-features`
  deja un crate solo con swash.
- Sin `unsafe` (`#![forbid(unsafe_code)]`), sin crate de base de fuentes, sin red.

## Comandos

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --no-default-features
cargo run --example inspect -- 16
cargo run --release --example bench -- 200000
```

## Pruebas

- Pruebas unitarias: orden de descubrimiento, coincidencia de familia, recorrido
  acotado, validación de tamaño de carga, redondeo de métricas, límites de
  caché, segmentación de grafemas, accesos de cobertura y caja de reemplazo.
- Pruebas de integración: `tests/engine.rs` (descubrimiento, determinismo de
  métricas, caché, redimensionado, reemplazo), `tests/errors.rs` (rutas de E/S
  tipadas y fuentes inválidas), `tests/clusters.rs` (composición de marcas
  combinantes/múltiples, caché y límites de clúster, selección de familia),
  `tests/metrics.rs` (invariantes de métricas y límites de rasterizado),
  `tests/render_adapter.rs` (contrato de glifos prestados).
- Las pruebas que necesitan fuentes del sistema se saltan limpiamente con
  `NoFontsFound`.

## Comprobaciones de release

Ejecutar `cargo doc --no-deps` (los avisos de documentación faltante son
warnings), verificar ambas configuraciones de features y mantener `Cargo.lock`
versionado para compilaciones reproducibles.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0`; los fragmentos heredan `GPL-3.0-or-later`.
