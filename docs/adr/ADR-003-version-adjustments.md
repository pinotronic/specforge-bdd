# ADR-003: Ajustes de versiones de dependencias respecto a la especificación

**Estado:** Aceptado  
**Fecha:** 2026-06-08

## Contexto

La especificación de implementación (sección 3.5) lista versiones objetivo para las dependencias.
Al confirmar la compatibilidad con Rust 1.88 (mínimo requerido) y las versiones publicadas en
crates.io al momento de la implementación, algunas versiones tuvieron que ajustarse.

## Decisiones por dependencia

### rusqlite — 0.32.1 en lugar de 0.39

La especificación indicaba `rusqlite = "0.39"`. La versión 0.39 no existe en crates.io; la serie
activa al momento de implementar es la 0.32.x. Se usa `rusqlite = "0.32"` con `features =
["bundled"]`. La API pública que usa el proyecto (`Connection`, `params!`, `Row`) es estable entre
versiones menores.

### rfd — 0.15 en lugar de 0.17

La especificación indicaba `rfd = "0.15"`. La versión 0.17.x existe pero introduce cambios en la
API del selector de archivos. Se mantiene `rfd = "0.15"` por coherencia con la especificación y
para evitar trabajo de migración no justificado en el MVP.

### gherkin — 0.15

Alineado con la especificación. La versión 0.16.0 existe pero no aporta funcionalidades
necesarias para el MVP.

### reqwest — 0.12 (nueva, no estaba en la especificación original)

Añadida como consecuencia de la integración de IA (ver ADR-002). Se eligió la versión 0.12 por
ser la versión estable actual y ser compatible con Rust 1.88.

### tokio — 1.x (nueva, solo dev-dependency)

Añadida para soporte async en pruebas futuras del cliente HTTP. No forma parte del binario de
producción.

## Consecuencias

- El `Cargo.lock` fija las versiones exactas usadas, garantizando reproducibilidad.
- Cuando se requiera actualizar `rusqlite` a una versión futura con número mayor, habrá que
  revisar el uso de `params!` y `Row::get` en `infrastructure/database/`.
- Las versiones de `iced` (0.14) y `uuid` (1.x) coinciden con la especificación y no requieren
  ajuste.
