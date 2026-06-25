use crate::infrastructure::ai::{
    claude::ClaudeAssistant, minimax::MinimaxAssistant, ollama::OllamaAssistant,
};

// ── input types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct ScenarioSuggestionInput {
    pub feature_title: String,
    pub rule_code: String,
    pub rule_title: String,
    pub rule_description: String,
}

#[derive(Debug, Clone)]
pub struct AmbiguityInput {
    pub text: String,
    pub context: String,
}

#[derive(Debug, Clone)]
pub struct StructureSuggestionInput {
    pub project_name: String,
    pub objective: String,
    pub actors: Vec<String>,
    pub features: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CoherenceInput {
    pub project_name: String,
    pub features_and_rules: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct FeatureTitleSuggestionInput {
    pub feature_code: String,
    pub current_title: String,
    pub project_name: String,
    pub project_objective: String,
    pub existing_features: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct FeatureDescriptionSuggestionInput {
    pub feature_code: String,
    pub feature_title: String,
    pub current_description: String,
    pub project_name: String,
    pub project_objective: String,
}

#[derive(Debug, Clone)]
pub struct RuleImprovementInput {
    pub rule_code: String,
    pub current_title: String,
    pub current_description: String,
    pub feature_code: String,
    pub feature_title: String,
    pub project_name: String,
    pub project_objective: String,
    pub existing_rules: Vec<String>,
}

// ── assistant ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum AiAssistant {
    Claude(ClaudeAssistant),
    Ollama(OllamaAssistant),
    MiniMax(MinimaxAssistant),
    NotConfigured,
}

impl AiAssistant {
    pub fn claude(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self::Claude(ClaudeAssistant::new(api_key, model))
    }

    pub fn ollama(model: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self::Ollama(OllamaAssistant::new(model, base_url))
    }

    pub fn minimax(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self::MiniMax(MinimaxAssistant::new(api_key, model))
    }

    pub fn is_configured(&self) -> bool {
        !matches!(self, Self::NotConfigured)
    }

    pub async fn suggest_scenarios(
        &self,
        input: ScenarioSuggestionInput,
    ) -> Result<String, String> {
        self.complete(&prompt_scenarios(&input)).await
    }

    pub async fn detect_ambiguity(&self, input: AmbiguityInput) -> Result<String, String> {
        self.complete(&prompt_ambiguity(&input)).await
    }

    pub async fn suggest_structure(
        &self,
        input: StructureSuggestionInput,
    ) -> Result<String, String> {
        self.complete(&prompt_structure(&input)).await
    }

    pub async fn review_coherence(&self, input: CoherenceInput) -> Result<String, String> {
        self.complete(&prompt_coherence(&input)).await
    }

    pub async fn suggest_feature_title(
        &self,
        input: FeatureTitleSuggestionInput,
    ) -> Result<String, String> {
        self.complete(&prompt_feature_title(&input)).await
    }

    pub async fn suggest_feature_description(
        &self,
        input: FeatureDescriptionSuggestionInput,
    ) -> Result<String, String> {
        self.complete(&prompt_feature_description(&input)).await
    }

    pub async fn suggest_rule_improvement(
        &self,
        input: RuleImprovementInput,
    ) -> Result<String, String> {
        self.complete(&prompt_rule_improvement(&input)).await
    }

    async fn complete(&self, prompt: &str) -> Result<String, String> {
        match self {
            Self::Claude(c) => c.complete(prompt).await,
            Self::Ollama(o) => o.complete(prompt).await,
            Self::MiniMax(m) => m.complete(prompt).await,
            Self::NotConfigured => Err("Configura un proveedor de IA en ⚙ Ajustes IA.".to_owned()),
        }
    }
}

// ── prompts ───────────────────────────────────────────────────────────────────

fn prompt_scenarios(input: &ScenarioSuggestionInput) -> String {
    format!(
        "Eres un experto en BDD (Behavior-Driven Development). \
Genera exactamente 3 escenarios Gherkin en español para la siguiente regla de negocio.

Funcionalidad: {feature}
Regla ({code}): {title}
Descripción: {desc}

Los escenarios deben cubrir:
1. Caso exitoso (camino feliz)
2. Caso de rechazo o error
3. Caso límite o alternativo

Usa este formato exacto para cada escenario:

Escenario: [título descriptivo]
  Dado que [contexto inicial]
  Cuando [acción del actor]
  Entonces [resultado observable]

Responde únicamente con los 3 escenarios Gherkin, sin explicaciones adicionales.",
        feature = input.feature_title,
        code = input.rule_code,
        title = input.rule_title,
        desc = input.rule_description
    )
}

fn prompt_ambiguity(input: &AmbiguityInput) -> String {
    format!(
        "Eres un analista de requisitos experto. Analiza el siguiente texto de especificación \
y detecta problemas de ambigüedad o imprecisión.

Contexto: {ctx}
Texto a analizar: \"{text}\"

Identifica:
1. Términos vagos o subjetivos (ej: rápido, adecuado, correcto, cuando sea necesario)
2. Condiciones sin criterios medibles o verificables
3. Casos extremos no contemplados
4. Sugerencias concretas de mejora para hacer el requisito preciso y testeable

Responde con una lista numerada de hallazgos. Si el texto es claro y preciso, indícalo.",
        ctx = input.context,
        text = input.text
    )
}

fn prompt_structure(input: &StructureSuggestionInput) -> String {
    let actors = if input.actors.is_empty() {
        "ninguno registrado todavía".to_owned()
    } else {
        input.actors.join(", ")
    };
    let features = if input.features.is_empty() {
        "ninguna registrada todavía".to_owned()
    } else {
        input.features.join(", ")
    };
    format!(
        "Eres un analista de sistemas con experiencia en captura de requisitos.

Sistema: {name}
Objetivo: {objective}
Actores ya registrados: {actors}
Funcionalidades ya registradas: {features}

Sugiere elementos que probablemente falten:
1. Hasta 4 funcionalidades adicionales que suelen necesitarse en sistemas similares
2. Actores que podrían no haberse considerado (si aplica)
3. Reglas de negocio o restricciones críticas a tener en cuenta
4. Casos de uso de error o excepción importantes

Sé específico y práctico. Adapta las sugerencias al dominio del sistema.",
        name = input.project_name,
        objective = input.objective,
        actors = actors,
        features = features
    )
}

fn prompt_coherence(input: &CoherenceInput) -> String {
    let context = input.features_and_rules.join("\n");
    format!(
        "Eres un revisor de especificaciones de software. Analiza estas especificaciones \
y detecta problemas de coherencia o completitud.

Sistema: {name}

Funcionalidades y reglas registradas:
{ctx}

Detecta:
1. Reglas contradictorias entre sí
2. Funcionalidades que se solapan o podrían fusionarse
3. Reglas sin casos de prueba suficientes (muy vagas)
4. Requisitos implícitos que deberían hacerse explícitos
5. Inconsistencias en la nomenclatura o terminología

Responde con una lista numerada de hallazgos concretos. \
Si las especificaciones son coherentes, indícalo.",
        name = input.project_name,
        ctx = context
    )
}

fn prompt_feature_title(input: &FeatureTitleSuggestionInput) -> String {
    let existing = if input.existing_features.is_empty() {
        "ninguna registrada todavía".to_owned()
    } else {
        input.existing_features.join(", ")
    };
    format!(
        "Eres un analista de sistemas con experiencia en captura de requisitos BDD. \
Debes proponer UN ÚNICO título alternativo, en español, para una funcionalidad del sistema.

Sistema: {name}
Objetivo del sistema: {objective}
Código de la funcionalidad: {code}
Título actual (puede estar vacío o ser vago): {current}
Funcionalidades ya registradas (evita duplicar o solapar): {existing}

Reglas estrictas:
- Devuelve SOLO el título propuesto, sin comillas, sin prefijos tipo \"Título:\", sin explicaciones.
- Entre 3 y 8 palabras.
- Estilo imperativo o infinitivo, orientado al usuario del sistema (ej: \"Registrar técnicos\", \"Consultar agenda del día\", \"Exportar reportes a PDF\").
- Debe ser específico y diferenciarse de las funcionalidades ya registradas.
- No inventes actores ni detalles que no se infieran del objetivo del sistema.

Título propuesto:",
        name = input.project_name,
        objective = input.project_objective,
        code = input.feature_code,
        current = input.current_title,
        existing = existing
    )
}

fn prompt_feature_description(input: &FeatureDescriptionSuggestionInput) -> String {
    format!(
        "Eres un analista de sistemas con experiencia en captura de requisitos BDD. \
Debes redactar o mejorar la DESCRIPCIÓN de una funcionalidad del sistema.

Sistema: {name}
Objetivo del sistema: {objective}
Código de la funcionalidad: {code}
Título de la funcionalidad: {title}
Descripción actual (puede estar vacía o ser vaga): {current}

Reglas estrictas:
- Devuelve SOLO el texto de la descripción, sin comillas, sin prefijos tipo \"Descripción:\", sin explicaciones adicionales.
- Entre 1 y 3 oraciones en español.
- Explica QUÉ hace el sistema en esta funcionalidad, PARA QUIÉN es útil y CUÁL es el valor de negocio.
- Usa lenguaje concreto y orientado al usuario final. Evita tecnicismos innecesarios.
- No inventes actores, pantallas ni reglas que no se infieran del título y el objetivo del sistema.

Descripción:",
        name = input.project_name,
        objective = input.project_objective,
        code = input.feature_code,
        title = input.feature_title,
        current = input.current_description
    )
}

fn prompt_rule_improvement(input: &RuleImprovementInput) -> String {
    let existing = if input.existing_rules.is_empty() {
        "ninguna registrada todavía".to_owned()
    } else {
        input.existing_rules.join("\n  - ")
    };
    format!(
        "Eres un analista de sistemas con experiencia en captura de requisitos BDD. \
Debes mejorar el TÍTULO y la DESCRIPCIÓN de una regla de negocio del sistema.

Sistema: {name}
Objetivo del sistema: {objective}
Funcionalidad a la que pertenece: {feature_code} — {feature_title}

Código de la regla: {rule_code}
Título actual (puede estar vacío o ser vago): {current_title}
Descripción actual (puede estar vacía o ser vaga): {current_description}

Otras reglas ya registradas en esta funcionalidad (evita duplicar o solapar):
  - {existing}

Tu tarea es proponer una versión MEJORADA del título y la descripción siguiendo estas reglas:
- El TÍTULO debe ser una oración corta (entre 4 y 12 palabras) que exprese la restricción con un sujeto claro (ej: \"El correo del técnico debe ser único en el sistema\"). Evita términos vagos como \"adecuado\", \"correctamente\", \"cuando sea posible\".
- La DESCRIPCIÓN debe explicar en 1-3 oraciones en qué condiciones se aplica la regla, qué condiciones deben cumplirse y qué ocurre si se incumple. Usa un lenguaje concreto y medible.
- Responde SIEMPRE en español.
- No inventes actores, pantallas ni reglas que no se infieran del contexto.

FORMATO OBLIGATORIO DE RESPUESTA (respeta EXACTAMENTE estas dos líneas, sin comillas ni prefijos adicionales):

TÍTULO: <aquí el título mejorado>

DESCRIPCIÓN: <aquí la descripción mejorada>",
        name = input.project_name,
        objective = input.project_objective,
        feature_code = input.feature_code,
        feature_title = input.feature_title,
        rule_code = input.rule_code,
        current_title = input.current_title,
        current_description = input.current_description,
        existing = existing
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenario_prompt_contains_rule_info() {
        let input = ScenarioSuggestionInput {
            feature_title: "Registro de técnicos".to_owned(),
            rule_code: "RN-001".to_owned(),
            rule_title: "Correo único".to_owned(),
            rule_description: "No se permiten correos duplicados".to_owned(),
        };
        let p = prompt_scenarios(&input);
        assert!(p.contains("Registro de técnicos"));
        assert!(p.contains("RN-001"));
        assert!(p.contains("Correo único"));
        assert!(p.contains("No se permiten correos duplicados"));
    }

    #[test]
    fn ambiguity_prompt_contains_text() {
        let input = AmbiguityInput {
            text: "El sistema debe ser rápido".to_owned(),
            context: "Sistema de pagos".to_owned(),
        };
        let p = prompt_ambiguity(&input);
        assert!(p.contains("El sistema debe ser rápido"));
        assert!(p.contains("Sistema de pagos"));
    }

    #[test]
    fn structure_prompt_handles_empty_actors_and_features() {
        let input = StructureSuggestionInput {
            project_name: "Agenda médica".to_owned(),
            objective: "Gestionar citas".to_owned(),
            actors: vec![],
            features: vec![],
        };
        let p = prompt_structure(&input);
        assert!(p.contains("ninguno registrado todavía"));
        assert!(p.contains("ninguna registrada todavía"));
    }

    #[test]
    fn structure_prompt_lists_existing_actors() {
        let input = StructureSuggestionInput {
            project_name: "X".to_owned(),
            objective: "Y".to_owned(),
            actors: vec!["Doctor".to_owned(), "Recepcionista".to_owned()],
            features: vec!["Registro".to_owned()],
        };
        let p = prompt_structure(&input);
        assert!(p.contains("Doctor, Recepcionista"));
        assert!(p.contains("Registro"));
    }

    #[test]
    fn coherence_prompt_contains_project_name() {
        let input = CoherenceInput {
            project_name: "Mi sistema".to_owned(),
            features_and_rules: vec!["FUN-001: Registro".to_owned()],
        };
        let p = prompt_coherence(&input);
        assert!(p.contains("Mi sistema"));
        assert!(p.contains("FUN-001: Registro"));
    }

    #[test]
    fn not_configured_returns_error_on_complete() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let assistant = AiAssistant::NotConfigured;
        let result = rt.block_on(async {
            assistant
                .suggest_scenarios(ScenarioSuggestionInput {
                    feature_title: "X".to_owned(),
                    rule_code: "R-1".to_owned(),
                    rule_title: "T".to_owned(),
                    rule_description: "D".to_owned(),
                })
                .await
        });
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("proveedor"));
    }

    #[test]
    fn feature_title_prompt_includes_context_and_code() {
        let input = FeatureTitleSuggestionInput {
            feature_code: "FUN-005".to_owned(),
            current_title: "funcion".to_owned(),
            project_name: "Agenda médica".to_owned(),
            project_objective: "Agendar citas entre doctores y pacientes".to_owned(),
            existing_features: vec!["FUN-001: Registrar doctores".to_owned()],
        };
        let p = prompt_feature_title(&input);
        assert!(p.contains("FUN-005"));
        assert!(p.contains("Agenda médica"));
        assert!(p.contains("Agendar citas entre doctores y pacientes"));
        assert!(p.contains("Registrar doctores"));
        assert!(p.contains("Título propuesto"));
    }

    #[test]
    fn feature_title_prompt_handles_empty_existing_features() {
        let input = FeatureTitleSuggestionInput {
            feature_code: "FUN-001".to_owned(),
            current_title: String::new(),
            project_name: "X".to_owned(),
            project_objective: "Y".to_owned(),
            existing_features: vec![],
        };
        let p = prompt_feature_title(&input);
        assert!(p.contains("ninguna registrada todavía"));
    }

    #[test]
    fn rule_improvement_prompt_includes_context_and_format() {
        let input = RuleImprovementInput {
            rule_code: "RN-001".to_owned(),
            current_title: "correo unico".to_owned(),
            current_description: "no duplicados".to_owned(),
            feature_code: "FUN-005".to_owned(),
            feature_title: "Registro de técnicos".to_owned(),
            project_name: "Agenda médica".to_owned(),
            project_objective: "Agendar citas".to_owned(),
            existing_rules: vec!["RN-002: Teléfono obligatorio".to_owned()],
        };
        let p = prompt_rule_improvement(&input);
        assert!(p.contains("RN-001"));
        assert!(p.contains("FUN-005"));
        assert!(p.contains("Registro de técnicos"));
        assert!(p.contains("correo unico"));
        assert!(p.contains("no duplicados"));
        assert!(p.contains("RN-002"));
        assert!(p.contains("TÍTULO: <"));
        assert!(p.contains("DESCRIPCIÓN: <"));
    }

    #[test]
    fn rule_improvement_prompt_handles_empty_existing_rules() {
        let input = RuleImprovementInput {
            rule_code: "RN-001".to_owned(),
            current_title: "t".to_owned(),
            current_description: "d".to_owned(),
            feature_code: "FUN-001".to_owned(),
            feature_title: "F".to_owned(),
            project_name: "P".to_owned(),
            project_objective: "O".to_owned(),
            existing_rules: vec![],
        };
        let p = prompt_rule_improvement(&input);
        assert!(p.contains("ninguna registrada todavía"));
    }
}
