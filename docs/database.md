# Base de datos — SpecForge BDD

## Ubicación

| Sistema | Ruta |
|---------|------|
| Windows | `%LOCALAPPDATA%\SpecForgeBDD\specforge.db` |
| Linux | `~/.local/share/specforge-bdd/specforge.db` |

El directorio se crea automáticamente al iniciar la aplicación.

## Migraciones

Las migraciones se aplican automáticamente al iniciar. El estado se registra en `schema_migrations`.
La versión actual es V1.

## Esquema

### schema_migrations
Registro de migraciones aplicadas.

| Columna | Tipo | Descripción |
|---------|------|-------------|
| version | INTEGER PK | Número de versión |
| applied_at | TEXT | Fecha ISO 8601 |

### projects
Proyectos de especificación.

| Columna | Tipo | Descripción |
|---------|------|-------------|
| id | TEXT PK | UUID v4 |
| name | TEXT | Nombre del proyecto |
| description | TEXT | Descripción |
| objective | TEXT | Objetivo principal |
| scope | TEXT | Alcance |
| exclusions | TEXT | Exclusiones |
| specification_level | TEXT | `Basic`, `Intermediate` o `Formal` |
| version | INTEGER | Versión del proyecto (incrementa en exportaciones) |
| created_at | TEXT | Timestamp RFC 3339 |
| updated_at | TEXT | Timestamp RFC 3339 |

### actors
Actores del sistema (FK → projects).

| Columna | Tipo | Descripción |
|---------|------|-------------|
| id | TEXT PK | UUID v4 |
| project_id | TEXT FK | → projects.id (CASCADE DELETE) |
| name | TEXT | Nombre del actor |
| kind | TEXT | `Person`, `ExternalSystem` o `AutomatedProcess` |
| description | TEXT | Responsabilidades |
| permissions | TEXT | Permisos o restricciones de acceso |
| created_at | TEXT | Timestamp RFC 3339 |
| updated_at | TEXT | Timestamp RFC 3339 |

### features
Funcionalidades (FK → projects).

| Columna | Tipo | Descripción |
|---------|------|-------------|
| id | TEXT PK | UUID v4 |
| project_id | TEXT FK | → projects.id (CASCADE DELETE) |
| code | TEXT | Código único, ej. `FUN-001` |
| title | TEXT | Título de la funcionalidad |
| description | TEXT | Descripción |
| actor_id | TEXT | → actors.id (SET NULL) |
| expected_result | TEXT | Resultado esperado |
| status | TEXT | `Draft`, `Valid`, `Warning` o `Error` |
| UNIQUE | | (project_id, code) |

### business_rules
Reglas de negocio (FK → features).

| Columna | Tipo | Descripción |
|---------|------|-------------|
| id | TEXT PK | UUID v4 |
| feature_id | TEXT FK | → features.id (CASCADE DELETE) |
| code | TEXT | Código único, ej. `RN-001` |
| title | TEXT | Título de la regla |
| description | TEXT | Descripción detallada |
| formal_required | INTEGER | `1` = regla formal (require esquema Z) |
| status | TEXT | `Draft`, `Valid`, `Warning` o `Error` |
| UNIQUE | | (feature_id, code) |

### formal_schemas
Esquemas Z para reglas formales (FK → business_rules).

| Columna | Tipo | Descripción |
|---------|------|-------------|
| id | TEXT PK | UUID v4 |
| rule_id | TEXT FK | → business_rules.id (CASCADE DELETE) |
| code | TEXT | Código, ej. `Z-001` |
| name | TEXT | Nombre del esquema |
| schema_kind | TEXT | `State` u `Operation` |
| state_definition | TEXT | Definición de estado / tipos |
| invariants | TEXT | Invariantes |
| preconditions | TEXT | Precondiciones (para operaciones) |
| postconditions | TEXT | Poscondiciones (para operaciones) |
| transitions | TEXT | Transiciones permitidas/prohibidas |
| UNIQUE | | (rule_id, code) |

### Tablas adicionales

| Tabla | Propósito |
|-------|-----------|
| `glossary_terms` | Términos del glosario del proyecto |
| `scenarios` | Escenarios Gherkin por regla |
| `scenario_steps` | Pasos de cada escenario |
| `examples` | Ejemplos concretos por regla |
| `tdd_test_cases` | Casos TDD asociados a escenarios |
| `validation_warnings` | Advertencias de validación persistidas |
| `exports` | Registro de exportaciones realizadas |

## Integridad

- Claves foráneas habilitadas (`PRAGMA foreign_keys = ON`)
- Modo WAL activado para mejor concurrencia (`PRAGMA journal_mode = WAL`)
- Eliminación en cascada desde `projects` hasta sus descendientes
- Índices en todas las columnas FK para consultas eficientes
