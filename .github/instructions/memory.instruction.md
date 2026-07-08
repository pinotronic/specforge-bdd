---
applyTo: '**'
---

# Memoria del proyecto

## Principios
- Claridad.
- Modularidad.
- Evolución.
- Aplicar TDD: Red, Green, Refactor.
- Aplicar Principios SOLID.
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
**Etapa 9 — Revisión visual** ✅ COMPLETADA (documentación pendiente de sincronizar)

### Tareas terminadas
- [x] Etapa 0: Preparación del repositorio
  - Cargo init, rustfmt.toml, .gitignore, estructura de directorios
  - ADR-001, config/ambiguity_terms.json, migrations/.gitkeep
  - Compilación, pruebas, clippy y formato: todos verdes
- [x] Etapa 1: Dominio mínimo — 12 IDs tipados, 6 enumeraciones, Project/Actor/Feature/BusinessRule
  - 39 pruebas unitarias
- [x] Etapa 2: Escenarios Gherkin — Example, Scenario, ScenarioStep, generador, validador
- [x] Etapa 3: SQLite y repositorios
  - Migraciones V1, conexión, PRAGMA foreign_keys, repos completos
  - sqlite_project_repository, sqlite_actor_repository, sqlite_feature_repository
  - sqlite_business_rule_repository, sqlite_formal_schema_repository
- [x] Etapa 4: Exportación Markdown
  - RequirementsGenerator, BddMarkdownGenerator, FeatureFileGenerator
  - FormalZGenerator, TddPlanGenerator, TraceabilityGenerator, ReadmeGenerator
  - JsonBackupGenerator, LocalExportService
- [x] Etapa 5: GUI base con iced
  - AppState, Message, navigation, sidebar, topbar, theme
  - Pantallas: home, project_form, project_detail, actors, features, rules
  - Pantallas: scenarios, tdd_plan, formal_spec, ai_settings
  - Componentes: empty_state, progress_card, help_panel
- [x] Etapa 6: Entrevista guiada — FlowEngine, progress.rs
- [x] Etapa 7: Plan TDD — TddFromRulesGenerator, tdd_plan screen
- [x] Etapa 8: Formal Z simplificado — FormalSchema, formal_spec screen, FormalZGenerator
- [x] Módulo IA opcional (fuera del MVP original — ver ADR-002)
  - infrastructure/ai/: assistant.rs, claude.rs, minimax.rs, ollama.rs
  - Botones ✨ en project_detail, rules, scenarios
  - Pantalla ai_settings con proveedores Claude, MiniMax, Ollama
- [x] Documentación completa (2026-06-08)
  - LICENSE (MIT)
  - ADR-002: integración de IA
  - ADR-003: ajustes de versiones
  - docs/architecture.md actualizado con módulo IA
  - docs/user-guide.md actualizado con sección IA
  - help_panel en todas las pantallas GUI

### Tareas pendientes
- [ ] Etapa 10: Empaquetado — binario release, icono, instalador Windows
- [ ] Tests de integración en tests/ (actualmente solo .gitkeep)
- [ ] Capturas de pantalla de la GUI para documentación

### Decisiones técnicas
- **Lenguaje**: Rust estable (mínimo 1.88), edición 2024
- **GUI**: iced 0.14 — multiplataforma, tipado fuerte, patrón Elm
- **Base de datos**: rusqlite 0.32 con feature bundled — SQLite local sin servidor
- **Gherkin**: gherkin 0.15 — validación de sintaxis de archivos .feature
- **Errores**: thiserror 2 para errores tipados; anyhow para propagación
- **IDs**: uuid 1 con v4 — identificadores únicos no predecibles
- **Timestamps**: chrono 0.4 — fechas con serde
- **Directorios del sistema**: directories 6 — rutas del SO para la base de datos
- **Diálogo de archivos**: rfd 0.15 — selector de carpeta para exportación
- **Logging**: tracing 0.1 + tracing-subscriber 0.3
- **Red (IA)**: reqwest 0.12 — exclusivamente para clientes de IA (ver ADR-002)
- **Arquitectura**: hexagonal simplificada — dominio, puertos, infraestructura, ui, generación, ia
- **Restricción clave**: domain/ no importa iced ni rusqlite

### Errores conocidos
- Ninguno conocido al 2026-06-08.

### Notas de versiones resueltas (ver ADR-003)
- rusqlite 0.32 (spec indicaba 0.39 — versión inexistente en crates.io)
- gherkin 0.15 (hay 0.16 disponible; se mantiene 0.15 según spec)
- rfd 0.15 (hay 0.17 disponible; se mantiene 0.15 según spec)
