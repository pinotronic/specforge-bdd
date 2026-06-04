# ADR-001: Selección de tecnologías para SpecForge BDD

**Estado:** Aceptado  
**Fecha:** 2026-06-04

## Contexto

SpecForge BDD es una aplicación de escritorio local para captura guiada de especificaciones BDD.
Requiere GUI multiplataforma, persistencia local, generación de documentos y validación Gherkin.

## Decisiones

### GUI — iced 0.14

Se eligió iced porque ofrece patrón Elm predecible, tipado fuerte, soporte multiplataforma
(Windows y Linux) y widgets suficientes para formularios e interfaces de captura.
La GUI debe permanecer desacoplada del dominio porque iced continúa evolucionando.

### Base de datos — rusqlite con bundled

SQLite satisface el requisito de base de datos local de archivo único sin servidor adicional.
La feature `bundled` garantiza portabilidad en Windows y Linux sin dependencia de librerías del SO.

### Validación Gherkin — gherkin 0.15

El crate `gherkin` de la familia cucumber-rs valida sintaxis de archivos `.feature` y detecta
errores antes de exportar. Mantiene compatibilidad con herramientas BDD externas.

### Errores tipados — thiserror 2 + anyhow 1

`thiserror` genera implementaciones de `Error` para errores de dominio e infraestructura.
`anyhow` simplifica la propagación de errores en capas de aplicación donde el tipo exacto
no importa al llamador.

### Identificadores — uuid v4

Los UUIDs v4 garantizan identificadores únicos y no predecibles para todas las entidades
sin necesidad de coordinación con la base de datos.

## Consecuencias

- El dominio es completamente independiente de iced y rusqlite.
- Los tests unitarios del dominio no requieren infraestructura.
- La arquitectura hexagonal permite sustituir iced o SQLite en etapas futuras.
- `bundled` incrementa el tiempo de compilación inicial pero elimina dependencias del sistema.
