# SpecForge BDD v0.1.0

Aplicación de escritorio para captura guiada de especificaciones BDD. Guía al usuario a través de
una entrevista estructurada y genera documentación lista para desarrollo:

- Especificación de requisitos
- Archivos `.feature` (Gherkin)
- Plan TDD con casos sugeridos
- Especificación Formal Z simplificada
- Matriz de trazabilidad

---

## Requisitos

| Requisito | Mínimo |
|-----------|--------|
| Sistema operativo | Windows 10/11 o Linux (x86-64) |
| Rust | 1.88 o superior |
| Espacio en disco | ~50 MB (incluye SQLite bundled) |

No requiere software adicional. La base de datos SQLite y todas las dependencias se incluyen en el binario.

---

## Compilar desde el código fuente

```bash
git clone <repositorio>
cd specforge-bdd

# Compilación de desarrollo
cargo build

# Compilación de release (binario optimizado)
cargo build --release
```

El binario de release se genera en:
- Windows: `target\release\specforge-bdd.exe`
- Linux: `target/release/specforge-bdd`

---

## Ejecutar

```bash
# Desarrollo
cargo run

# Release
./target/release/specforge-bdd        # Linux
target\release\specforge-bdd.exe      # Windows
```

---

## Flujo de uso

```
1. Inicio — Crear o abrir un proyecto existente
2. Información — Nombre y objetivo del sistema
3. Actores — Registrar personas, sistemas externos y procesos
4. Funcionalidades — Definir qué hace el sistema
5. Reglas de negocio — Añadir restricciones a cada funcionalidad
   └── Botón "Z" para marcar una regla como formal
6. Escenarios — Generar y exportar archivo .feature (Gherkin)
7. Plan TDD — Generar PLAN_TDD.md con casos sugeridos
8. Formal Z — Capturar esquemas Z para reglas formales
   └── Exportar ESPECIFICACION_FORMAL_Z.md
```

---

## Datos y exportaciones

### Base de datos

Los datos se guardan automáticamente en SQLite:

| Sistema | Ruta |
|---------|------|
| Windows | `%LOCALAPPDATA%\SpecForgeBDD\specforge.db` |
| Linux | `~/.local/share/specforge-bdd/specforge.db` |

### Archivos exportados

Los documentos generados se guardan en:

| Sistema | Ruta |
|---------|------|
| Windows | `%LOCALAPPDATA%\SpecForgeBDD\exports\` |
| Linux | `~/.local/share/specforge-bdd/exports/` |

**Archivos que genera la aplicación:**

| Archivo | Contenido |
|---------|-----------|
| `<proyecto>.feature` | Escenarios Gherkin por funcionalidad |
| `<proyecto>_PLAN_TDD.md` | Casos de prueba sugeridos con tipo (Unitaria/Integración) |
| `<proyecto>_ESPECIFICACION_FORMAL_Z.md` | Esquemas Z con estado, invariantes, pre/poscondiciones |

---

## Pruebas

```bash
# Ejecutar todas las pruebas
cargo test

# Verificar formato
cargo fmt --check

# Análisis estático
cargo clippy --all-targets --all-features -- -D warnings
```

**Resultado de las pruebas en v0.1.0:** 168 pruebas — 0 fallos.

---

## Estructura del proyecto

```
specforge-bdd/
├── src/
│   ├── main.rs                 — Punto de entrada
│   ├── lib.rs                  — Raíz de la biblioteca
│   ├── domain/                 — Entidades y reglas de negocio
│   ├── ports/                  — Traits (interfaces)
│   ├── infrastructure/         — SQLite y sistema de archivos
│   ├── generation/             — Generadores de documentos
│   ├── validation/             — Validadores Gherkin y de dominio
│   ├── interview/              — Motor de flujo y progreso
│   └── ui/                     — Interfaz gráfica (iced)
├── migrations/                 — Scripts SQL de migración
├── config/
│   └── ambiguity_terms.json    — Términos ambiguos configurables
├── docs/
│   ├── architecture.md         — Arquitectura hexagonal
│   ├── database.md             — Esquema SQLite
│   ├── user-guide.md           — Guía de usuario detallada
│   └── adr/                    — Decisiones de arquitectura
└── tests/                      — Pruebas de integración y aceptación
```

---

## Pendientes futuros

- Integración con Ollama para sugerencias asistidas por IA
- Exportar historias de usuario y backlog técnico
- Importar desde archivos `.feature` existentes
- Integración con Git (commit automático de specs)
- Exportación compatible con Obsidian
- Validación formal con Community Z Tools
- Instalador para Windows (MSI)
- Soporte de plantillas por dominio

---

## Licencia

MIT — ver `LICENSE` para detalles.
