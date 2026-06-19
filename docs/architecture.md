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
| `domain/` | Entidades (`Project`, `Actor`, `Feature`, `BusinessRule`, `FormalSchema`, `Task`, `TeamMember`, `NfRequirement`, `RiskItem`), errores, IDs tipados, enumeraciones |
| `ports/` | Traits de repositorio para todas las entidades + `ExportService` |
| `infrastructure/database/` | Implementaciones SQLite de todos los repositorios |
| `infrastructure/filesystem/` | `LocalExportService` — escribe archivos a disco |
| `generation/` | Generadores de documentos y datos semilla del backlog |
| `validation/` | `ScenarioValidator`, `GherkinParserAdapter` |
| `interview/` | `FlowEngine` — calcula el paso actual y el progreso del proyecto |
| `ui/` | Pantallas y componentes iced |

## Entidades del dominio

| Entidad | Campos clave | ID |
|---------|-------------|-----|
| `Project` | name, objective, level, version | `ProjectId` |
| `Actor` | name, kind, description | `ActorId` |
| `Feature` | code, title | `FeatureId` |
| `BusinessRule` | code, title, description, is_formal | `BusinessRuleId` |
| `FormalSchema` | code, name, kind, state, invariants, pre/post, transitions | `FormalSchemaId` |
| `TeamMember` | name, role (TeamRole), email | `TeamMemberId` |
| `Task` | title, stage (SdlcStage), priority (TaskPriority), status (TaskStatus), assignee_id | `TaskId` |
| `NfRequirement` | description, category (NfCategory), criteria, priority | `NfRequirementId` |
| `RiskItem` | description, probability, impact, mitigation, stage | `RiskItemId` |

## Generadores

| Generador | Entrada | Salida |
|-----------|---------|--------|
| `feature_file_generator` | `Vec<Feature>` con reglas y escenarios | Texto `.feature` (Gherkin) |
| `bdd_markdown_generator` | `ProjectExportData` | `ESPECIFICACION_BDD.md` |
| `tdd_from_rules_generator` | `Vec<(Feature, Vec<BusinessRule>)>` | `PLAN_TDD.md` |
| `formal_z_generator` | `Vec<FormalZRuleInput>` | `ESPECIFICACION_FORMAL_Z.md` |
| `design_pattern_suggester` | `Vec<Feature>`, reglas, actores | Markdown + lista de patrones |
| `solid_review_generator` | `SolidReviewInput` | Checklist SOLID en Markdown |
| `task_list_generator` | `TaskListInput` / `(n_features, n_actors, n_rules)` | Markdown o `Vec<SeedTask>` |
| `traceability_generator` | Features, reglas, escenarios | Matriz de trazabilidad |

`seed_tasks(n_features, n_actors, n_rules) → Vec<SeedTask>` es la función que alimenta el backlog interactivo: convierte las plantillas de tareas por rol en entidades `Task` persistibles.

## Pantallas UI

La barra lateral está organizada en cinco secciones:

| Sección | Pantallas |
|---------|-----------|
| **Definición** | Información, Actores, Funcionalidades (→ Reglas) |
| **Análisis y diseño** | Análisis (RNF + riesgos), Diseño (patrones + SOLID) |
| **Especificación** | Escenarios (Gherkin), Formal Z |
| **Construcción** | Plan TDD |
| **Proceso** | Equipo, Tareas, Validación, Auditoría, Implementación |

## Módulo de IA (opcional)

```
infrastructure/ai/
├── assistant.rs   — trait AiAssistant: describe las operaciones disponibles
├── claude.rs      — implementación para Anthropic Claude (REST)
├── minimax.rs     — implementación para MiniMax M3 (REST)
└── ollama.rs      — implementación para Ollama local (REST localhost)
```

El proveedor activo se selecciona en `ui/screens/ai_settings.rs` y se guarda en `AppState`.
Las claves API solo existen en memoria; no se persisten en SQLite.
El proveedor predeterminado es `None`: la aplicación funciona offline sin configurar IA.
Ver ADR-002 para la justificación de esta adición fuera del alcance original del MVP.

Dependencia de red: `reqwest 0.12` — usada exclusivamente por los clientes de IA.
Si el módulo de IA se elimina, `reqwest` puede removerse del `Cargo.toml` sin impacto en el resto.

## Flujo de datos al exportar (documentos)

```
AppState
  → feature_repo.list_by_project()    → Vec<Feature>
  → rule_repo.list_by_feature()       → Vec<BusinessRule>
  → FormalZGenerator::generate()      → String (contenido Markdown)
  → std::fs::write()                  → archivo en disco
```

Los generadores son funciones puras: misma entrada → misma salida, sin efectos secundarios.

## Flujo del backlog interactivo

```
Message::SeedBacklog(project_id)
  → seed_tasks(n_features, n_actors, n_rules)   → Vec<SeedTask>
  → por cada SeedTask: busca TeamMember por rol  → Option<TeamMemberId>
  → Task::new(...)                               → Task validada
  → task_repo.create(&task)                      → SQLite tasks table
  → task_repo.list_by_project()                  → AppState.tasks

Message::UpdateTaskStatus(task_id, status)
  → task_repo.update_status()                    → SQLite (updated_at refresh)
  → AppState.tasks[i].set_status()               → actualización in-memory

Message::ExportBacklogJson
  → construye JSON con team_members para names   → String
  → std::fs::write(<proyecto>_BACKLOG.json)      → archivo en disco
```

La asignación de tareas es por coincidencia de `TeamRole::to_string()` con `SeedTask.role_name`. Si no hay miembro con ese rol, la tarea queda sin asignar (sección "Sin asignar" en la UI).
