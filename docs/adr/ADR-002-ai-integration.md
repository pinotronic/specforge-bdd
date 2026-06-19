# ADR-002: Integración de IA como módulo opcional post-MVP

**Estado:** Aceptado  
**Fecha:** 2026-06-08

## Contexto

La especificación original (secciones 4.2 y 29) excluía explícitamente la integración de IA del
MVP, con la intención de mantener la complejidad baja durante las etapas iniciales. Sin embargo,
al implementar el dominio y la generación de documentos se identificó que las funciones de IA
aportarían valor inmediato sin alterar las capas de dominio ni infraestructura existentes.

## Decisión

Se incorporó el módulo `src/infrastructure/ai/` con soporte para tres proveedores:

| Módulo | Proveedor | Protocolo |
|--------|-----------|-----------|
| `claude.rs` | Anthropic Claude | REST — `api.anthropic.com` |
| `minimax.rs` | MiniMax M3 | REST — `api.minimax.chat` |
| `ollama.rs` | Ollama (local) | REST — `localhost:11434` |

Un trait `AiAssistant` definido en `assistant.rs` desacopla la UI de cualquier proveedor concreto.
La pantalla `ui/screens/ai_settings.rs` permite al usuario elegir y configurar el proveedor en
tiempo de ejecución. Las claves API se mantienen solo en memoria (no se persisten en SQLite ni en
archivos).

Las funciones IA expuestas son:

- **Sugerir estructura con IA** — pantalla de información del proyecto
- **Revisar ambigüedad con IA** — pantalla de reglas de negocio
- **Sugerir escenarios con IA** — pantalla de escenarios
- **Revisar coherencia** — pantalla de escenarios

Todos los botones IA son opcionales: si no hay proveedor configurado, aparecen deshabilitados y el
flujo funciona completamente sin IA.

## Consecuencias

- Se agrega `reqwest 0.12` (con `features = ["json"]`) como dependencia de red. Esto viola la
  restricción original de "no integrar llamadas de red en el MVP", por lo que esta decisión debe
  quedar documentada.
- Se agrega `tokio` como dev-dependency (entorno async para pruebas futuras del cliente HTTP).
- El módulo `infrastructure/ai/` es independiente del dominio y no afecta las pruebas unitarias
  existentes.
- El proveedor `None` (predeterminado) garantiza que la aplicación funcione offline.
- La arquitectura hexagonal facilita sustituir o eliminar cualquier proveedor en el futuro.

## Alternativas consideradas

- **Posponer completamente**: habría requerido refactorizar la UI posteriormente para insertar los
  botones IA, generando más fricción que incorporarlos desde el inicio como opcionales.
- **Solo Ollama (local)**: se descartó porque no todos los usuarios tienen capacidad de hardware
  para modelos locales; Claude y MiniMax cubren el caso de usuarios sin GPU.
