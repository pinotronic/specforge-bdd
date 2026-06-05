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
