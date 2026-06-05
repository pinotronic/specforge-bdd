# Arquitectura — SpecForge BDD

SpecForge BDD usa **arquitectura hexagonal simplificada** (también llamada "puertos y adaptadores").

## Capas

```
┌─────────────────────────────────────────────────────┐
│  UI (iced)                                          │
│  Pantallas, componentes, mensajes                   │
├─────────────────────────────────────────────────────┤
│  Application                                        │
│  Coordinación (actualmente en AppState)             │
├───────────────────────┬─────────────────────────────┤
│  Domain               │  Generation                 │
│  Entidades, reglas    │  Generadores de documentos  │
│  Validaciones         │  (no escriben a disco)      │
├───────────────────────┴─────────────────────────────┤
│  Ports (traits)                                     │
│  ProjectRepository, ActorRepository, ...            │
├─────────────────────────────────────────────────────┤
│  Infrastructure                                     │
│  SQLite, sistema de archivos                        │
└─────────────────────────────────────────────────────┘
```

## Reglas de dependencia

- `domain/` no importa `iced`, `rusqlite` ni módulos de infraestructura.
- `ui/` no ejecuta SQL directamente; usa repositorios a través de `AppState`.
- `generation/` recibe estructuras del dominio y devuelve texto. No escribe a disco.
- `infrastructure/` implementa los traits definidos en `ports/`.

## Módulos principales

| Módulo | Responsabilidad |
|--------|----------------|
| `domain/` | Entidades (`Project`, `Actor`, `Feature`, `BusinessRule`, `FormalSchema`, etc.), errores, IDs tipados, enumeraciones |
| `ports/` | Traits `ProjectRepository`, `ActorRepository`, `FeatureRepository`, `BusinessRuleRepository`, `FormalSchemaRepository`, `ExportService` |
| `infrastructure/database/` | Implementaciones SQLite de los repositorios |
| `infrastructure/filesystem/` | `LocalExportService` — escribe archivos a disco |
| `generation/` | Generadores de `.feature`, `PLAN_TDD.md`, `ESPECIFICACION_FORMAL_Z.md`, etc. |
| `validation/` | `ScenarioValidator`, `GherkinParserAdapter` |
| `interview/` | `FlowEngine` — calcula el paso actual y el progreso del proyecto |
| `ui/` | Pantallas y componentes iced |

## Flujo de datos al exportar

```
AppState
  → feature_repo.list_by_project()    → Vec<Feature>
  → rule_repo.list_by_feature()       → Vec<BusinessRule>
  → FormalZGenerator::generate()      → String (contenido Markdown)
  → std::fs::write()                  → archivo en disco
```

Los generadores son funciones puras: misma entrada → misma salida, sin efectos secundarios.
