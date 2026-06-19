# Guía de usuario — SpecForge BDD

## Inicio rápido

1. Ejecuta la aplicación: `cargo run` (desarrollo) o el binario de release.
2. En la pantalla de inicio, presiona **+ Nuevo proyecto**.
3. Ingresa el nombre y selecciona el nivel: Básico, Intermedio o Formal.
4. Sigue el flujo guiado por la barra lateral izquierda.

---

## Niveles de especificación

| Nivel | Documenta |
|-------|-----------|
| Básico | Requisitos + escenarios BDD |
| Intermedio | Requisitos + BDD + plan TDD |
| Formal | Requisitos + BDD + especificación Z + plan TDD |

El nivel puede cambiarse en cualquier momento sin perder datos.

---

## Flujo paso a paso

### 1. Información del proyecto

Rellena **nombre** y **objetivo** del sistema. El objetivo describe el problema que resuelve.
Presiona **Guardar objetivo** para persistir el cambio. El indicador de avance en la topbar se actualiza.

### 2. Actores

Un actor es quien interactúa con el sistema:
- **Persona**: usuario humano (ej. Recepcionista, Gerente)
- **Sistema externo**: API o servicio tercero (ej. Pasarela de pagos)
- **Proceso automático**: tarea programada (ej. Envío de reportes nocturnos)

Ingresa nombre, tipo y descripción opcional. Presiona **+ Agregar actor**.

### 3. Funcionalidades

Una funcionalidad describe qué puede hacer el sistema:
- **Código**: identificador único, ej. `FUN-001`
- **Título**: descripción breve, ej. "Registro de técnicos"

Desde la lista de funcionalidades, usa el botón **Reglas** para acceder a sus reglas de negocio.

### 4. Reglas de negocio

Las reglas imponen restricciones a una funcionalidad:
- **Código**: ej. `RN-001`
- **Título**: ej. "El correo debe ser único"
- **Descripción**: explica cuándo aplica la regla

**Botón Z**: marca/desmarca la regla como **formal** (requerida para generar un esquema Z).
Las reglas formales aparecen en la pantalla de Especificación Formal Z.

### 5. Escenarios (Gherkin)

Presiona **Generar vista previa .feature** para ver el contenido Gherkin generado. La aplicación
crea un escenario por regla con los pasos Dado/Cuando/Entonces.

Presiona **Exportar archivo .feature** para guardar el archivo en disco.

### 6. Plan TDD

Presiona **Generar plan TDD** para ver los casos de prueba sugeridos. Se generan dos casos por regla:

- **TDD-NNN: Aceptar cuando \<regla\>** — caso exitoso, tipo Unitaria
- **TDD-NNN: Rechazar cuando no se cumple \<regla\>** — caso de rechazo, tipo Unitaria

Presiona **Exportar PLAN_TDD.md** para guardar el plan.

### 7. Especificación Formal Z (solo niveles Intermedio y Formal)

Para reglas marcadas como formales:

1. Selecciona la regla en el desplegable.
2. Elige el tipo de esquema: **Estado** (con invariantes) u **Operación** (con pre/poscondiciones).
3. Rellena los campos:
   - **Estado / Tipos**: declaraciones de tipo, ej. `citasActivas : ℙ CITA`
   - **Invariantes**: condiciones que siempre deben cumplirse
   - **Precondiciones**: condiciones para ejecutar la operación
   - **Poscondiciones**: estado resultante después de la operación
   - **Transiciones**: transiciones de estado permitidas/prohibidas
4. Presiona **+ Agregar esquema Z**.

Presiona **Generar vista previa Z** y luego **Exportar ESPECIFICACION_FORMAL_Z.md**.

---

## Ciclo de vida completo (SDLC)

La sección **Proceso** en la barra lateral cubre las etapas posteriores a la especificación.

### Equipo

Registra los integrantes del proyecto antes de generar el backlog.

| Campo | Descripción |
|-------|-------------|
| Nombre | Nombre completo del integrante |
| Rol | ProductOwner, Analista de Negocio, Arquitecto, Desarrollador Backend/Frontend/Full Stack, Tester, DevOps, Auditor de Seguridad, Tech Lead |
| Email | Opcional — referencia de contacto |

Los integrantes registrados se usan para asignar tareas automáticamente según su rol.

### Análisis

Registra dos tipos de artefactos:

**Requisitos no funcionales (RNF):**
- Categoría: Rendimiento, Seguridad, Usabilidad, Confiabilidad, Escalabilidad, Mantenibilidad
- Descripción y criterio de aceptación medible

**Ítems de riesgo:**
- Probabilidad e impacto: Bajo, Medio, Alto, Crítico
- Puntuación = probabilidad × impacto (1–16)
- Plan de mitigación

### Diseño

Presiona **Analizar proyecto** para obtener:
- **Patrones de diseño sugeridos**: el sistema identifica hasta 8 patrones relevantes (Repository, Factory, Strategy, Observer, CQRS, etc.) basándose en palabras clave en funcionalidades y reglas.
- **Revisión SOLID**: checklist de los 5 principios aplicados al contenido del proyecto.

Ambos documentos pueden exportarse como `.md`.

---

## Backlog interactivo de tareas

La pantalla **Tareas** convierte el proyecto en un backlog de acción inmediata.

### Sembrar el backlog

Presiona **Sembrar backlog inicial** para generar automáticamente tareas organizadas por etapa SDLC y rol. Las tareas se asignan al integrante del equipo cuyo rol coincida. El botón se desactiva automáticamente una vez que existen tareas, evitando duplicados.

Se generan tareas para las 9 etapas: Toma de requisitos → Análisis → Diseño → Especificación → Creación de pruebas → Codificación → Validación → Auditoría → Implementación.

### Gestión del estado

Cada tarea muestra una pastilla de prioridad y un botón de estado. Al hacer clic en el estado la tarea avanza al siguiente:

```
Pendiente → En progreso → Hecho → Bloqueado → Pendiente
```

El cambio se persiste inmediatamente en la base de datos.

### Filtros

| Filtro | Opciones |
|--------|----------|
| Etapa | Todas + las 9 etapas SDLC |
| Estado | Todos + Pendiente / En progreso / Hecho / Bloqueado |

Los filtros son independientes y se combinan: puedes ver solo las tareas "En progreso" de la etapa "Codificación".

### Estadísticas

La barra superior muestra en tiempo real:
`Total · Pendientes · En progreso · Hechas · Bloqueadas`

### Exportar a JSON

Presiona **Exportar JSON** para generar `<proyecto>_BACKLOG.json`. El formato es compatible con herramientas de importación de Jira, Linear y GitHub Projects.

```json
[
  {
    "id": "uuid",
    "title": "Implementar lógica de negocio para 3 funcionalidad(es)",
    "stage": "Codificación",
    "priority": "Crítica",
    "status": "En progreso",
    "assignee": "Ana García"
  }
]
```

---

## Validación, Auditoría e Implementación

### Validación

Muestra un resumen de todos los artefactos registrados (actores, funcionalidades, reglas, RNF, riesgos) con un checklist de criterios de completitud. Exporta un informe `_VALIDACION.md`.

### Auditoría

Genera una revisión SOLID enfocada en el código y la arquitectura. Exporta `_REVISION_SOLID.md`.

### Implementación

Punto de empaquetado final: exporta en un solo paso el archivo `.feature`, el plan TDD y los documentos de especificación.

---

## Asistente IA (opcional)

SpecForge BDD puede conectarse a un proveedor de inteligencia artificial para sugerir estructura,
detectar ambigüedades y proponer escenarios adicionales. La IA es completamente opcional; todas las
funciones del flujo principal funcionan sin ella.

### Acceder a los ajustes

Presiona **⚙ IA** en la barra lateral para abrir la pantalla de ajustes.

### Proveedores disponibles

| Proveedor | Tipo | Requisito |
|-----------|------|-----------|
| Claude (Anthropic) | Nube | API key de `console.anthropic.com` |
| MiniMax M3 | Nube | API key de `platform.minimaxi.com` |
| Ollama | Local | Ollama corriendo en `localhost:11434` |

**Modelos sugeridos para Claude:** `claude-haiku-4-5-20251001` (rápido) o `claude-sonnet-4-6`
(mayor calidad).

### Seguridad

La clave API solo se guarda en memoria durante la sesión. Al cerrar la aplicación se descarta.
No se persiste en la base de datos ni en archivos del sistema.

### Funciones IA disponibles

| Botón | Pantalla | Descripción |
|-------|----------|-------------|
| ✨ Sugerir estructura | Información del proyecto | Propone actores y funcionalidades según el objetivo |
| ✨ Revisar ambigüedad | Reglas de negocio | Detecta términos vagos en las reglas |
| ✨ Sugerir escenarios | Escenarios | Propone casos Gherkin que pueden faltar |
| ✨ Revisar coherencia | Escenarios | Verifica que los escenarios sean consistentes entre sí |

---

## Tema claro / oscuro

Presiona el botón **☀** o **🌙** en la esquina superior derecha de la topbar para cambiar el tema.

---

## Archivos generados

Los archivos se guardan en:
- Windows: `%LOCALAPPDATA%\SpecForgeBDD\exports\`
- Linux: `~/.local/share/specforge-bdd/exports/`

| Archivo | Contenido |
|---------|-----------|
| `<proyecto>.feature` | Escenarios Gherkin válidos |
| `<proyecto>_PLAN_TDD.md` | Plan de pruebas TDD |
| `<proyecto>_ESPECIFICACION_FORMAL_Z.md` | Especificación formal Z |
| `<proyecto>_PATRONES_DISEÑO.md` | Patrones de diseño sugeridos |
| `<proyecto>_REVISION_SOLID.md` | Checklist SOLID |
| `<proyecto>_VALIDACION.md` | Informe de validación |
| `<proyecto>_BACKLOG.json` | Backlog de tareas para Jira/Linear/GitHub |

---

## Atajos de navegación

La barra lateral muestra los pasos del proyecto activo. Puedes navegar entre ellos en cualquier
orden. Los botones ← y → en cada pantalla siguen el flujo secuencial sugerido.

---

## Respaldo y migración

La base de datos SQLite es un archivo portátil. Para respaldarlo:

```bash
# Windows
copy %LOCALAPPDATA%\SpecForgeBDD\specforge.db specforge_backup.db

# Linux
cp ~/.local/share/specforge-bdd/specforge.db specforge_backup.db
```

Para migrar entre equipos, copia el archivo `.db` a la misma ubicación en el equipo destino.

---

## Resolución de problemas

| Síntoma | Causa probable | Solución |
|---------|---------------|----------|
| La app no inicia | Falta GPU compatible | Asegúrate de tener drivers gráficos actualizados |
| "Error al guardar" al crear proyecto | Problema de permisos en directorio de datos | Verifica que `%LOCALAPPDATA%\SpecForgeBDD\` sea accesible |
| El archivo .feature no se abre | Extensión no asociada | Ábrelo con VS Code, IntelliJ IDEA o cualquier editor de texto |
| Funcionalidades no aparecen en Formal Z | Ninguna regla marcada como formal | Ve a Reglas y presiona el botón "Z" en al menos una regla |
