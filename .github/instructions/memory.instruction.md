---
applyTo: '**'
---

# Memoria del proyecto

## Principios
- Claridad.
- Modularidad.
- Evolución.
- Aplicar TDD: Red, Green, Refactor.
- Mantener dominio independiente de GUI y SQLite.
- Realizar cambios pequeños y verificables.
- Ejecutar pruebas con frecuencia.
- No dejar marcadores como "resto del código".
- No omitir implementaciones solicitadas.

## Validación obligatoria
Ejecutar antes de cerrar cada etapa:

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## Estado

### Etapa actual
**Etapa 1 — Dominio mínimo** ✅ COMPLETADA

### Tareas terminadas
- [x] Crear repositorio Git
- [x] Crear proyecto con Cargo (edición 2024, rust-version 1.88)
- [x] Configurar rustfmt.toml (edition 2024, max_width 100)
- [x] Crear .gitignore
- [x] Crear estructura inicial de directorios
- [x] Crear .github/instructions/memory.instruction.md
- [x] Crear docs/adr/ADR-001-tech-stack.md
- [x] Crear config/ambiguity_terms.json
- [x] Crear migrations/.gitkeep y tests/.gitkeep
- [x] Confirmar compilación: cargo check ✅
- [x] Confirmar pruebas: cargo test ✅
- [x] Confirmar clippy: cargo clippy -D warnings ✅
- [x] Confirmar formato: cargo fmt --check ✅
- [x] Etapa 1: Dominio mínimo — commit a53b5c2
  - src/lib.rs + macro typed_id! para 12 IDs tipados
  - DomainError (thiserror): EmptyName, EmptyTitle, EmptyCode, EmptyDescription
  - 6 enumeraciones con Display
  - Project, Actor, Feature, BusinessRule con validaciones
  - ProjectSummary (read model) con From<&Project>
  - 39 pruebas unitarias en verde

### Tareas pendientes
- [ ] Etapa 2: Escenarios Gherkin (Example, Scenario, ScenarioStep, generador, validador)
- [ ] Etapa 2: Escenarios Gherkin
- [ ] Etapa 3: SQLite y repositorios
- [ ] Etapa 4: Exportación Markdown
- [ ] Etapa 5: GUI base con iced
- [ ] Etapa 6: Entrevista guiada
- [ ] Etapa 7: Plan TDD
- [ ] Etapa 8: Formal Z simplificado
- [ ] Etapa 9: Revisión visual
- [ ] Etapa 10: Empaquetado

### Decisiones técnicas
- **Lenguaje**: Rust estable 1.93.1 (mínimo requerido: 1.88), edición 2024
- **GUI**: iced 0.14.0 — multiplataforma, tipado fuerte, patrón Elm
- **Base de datos**: rusqlite 0.32.1 con feature bundled — SQLite local sin servidor
- **Gherkin**: gherkin 0.15.0 — validación de sintaxis de archivos .feature
- **Errores**: thiserror 2 para errores tipados; anyhow para propagación en capas de aplicación
- **IDs**: uuid 1 con v4 — identificadores únicos no predecibles
- **Timestamps**: chrono 0.4 — fechas con serde para serialización
- **Directorios del sistema**: directories 6 — rutas del SO para la base de datos
- **Diálogo de archivos**: rfd 0.15 — selector de carpeta para exportación
- **Logging**: tracing 0.1 + tracing-subscriber 0.3
- **Arquitectura**: hexagonal simplificada — dominio, puertos, infraestructura, ui, generación
- **Restricción clave**: domain/ no importa iced ni rusqlite

### Errores conocidos
- Ninguno en Etapa 0.

### Notas de versiones resueltas
- rusqlite 0.32.1 (spec indicaba 0.39 — el más reciente compatible con Rust 1.88 es 0.32.1)
- gherkin 0.15.0 (hay 0.16.0 disponible; se usa 0.15 según spec)
- rfd 0.15.4 (hay 0.17.2 disponible; se usa 0.15 según spec)
