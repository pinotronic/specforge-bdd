use specforge_bdd::domain::{
    enums::{ActorKind, SchemaKind, SpecificationLevel},
    ids::{ActorId, BusinessRuleId, FeatureId, FormalSchemaId, ProjectId},
};

use crate::ui::screens::formal_spec::FormalRuleOption;

#[derive(Debug, Clone, PartialEq)]
pub enum AiProviderType {
    None,
    Claude,
    MiniMax,
    Ollama,
}

impl std::fmt::Display for AiProviderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => write!(f, "Sin proveedor"),
            Self::Claude => write!(f, "Claude API"),
            Self::MiniMax => write!(f, "MiniMax M3"),
            Self::Ollama => write!(f, "Ollama (local)"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    // ── home ──────────────────────────────────────────────────────────────
    GoToHome,
    GoToNewProject,
    RequestDeleteProject(ProjectId),
    ConfirmDeleteProject(ProjectId),
    CancelDelete,

    // ── new-project form ──────────────────────────────────────────────────
    FormNameChanged(String),
    FormLevelChanged(SpecificationLevel),
    CreateProject,

    // ── project navigation ────────────────────────────────────────────────
    OpenProject(ProjectId),
    GoToProjectInfo(ProjectId),
    GoToActors(ProjectId),
    GoToFeatures(ProjectId),
    GoToRules(ProjectId, FeatureId),
    GoToScenarioReview(ProjectId),
    GoToTddPlan(ProjectId),
    GoToFormalSpec(ProjectId),
    GoToAiSettings,

    // ── project info ─────────────────────────────────────────────────────
    ProjectObjectiveChanged(String),
    SaveProjectObjective(ProjectId),

    // ── actors ────────────────────────────────────────────────────────────
    ActorNameChanged(String),
    ActorKindChanged(ActorKind),
    ActorDescChanged(String),
    CreateActor(ProjectId),
    DeleteActor(ActorId, ProjectId),

    // ── features ──────────────────────────────────────────────────────────
    FeatureCodeChanged(String),
    FeatureTitleChanged(String),
    CreateFeature(ProjectId),
    DeleteFeature(FeatureId, ProjectId),

    // ── rules ─────────────────────────────────────────────────────────────
    RuleCodeChanged(String),
    RuleTitleChanged(String),
    RuleDescChanged(String),
    CreateRule(FeatureId, ProjectId),
    DeleteRule(BusinessRuleId, FeatureId, ProjectId),
    ToggleRuleFormal(BusinessRuleId, FeatureId, ProjectId),

    // ── scenarios ─────────────────────────────────────────────────────────
    GenerateFeatureFile(ProjectId),
    ExportFeatureFile,

    // ── tdd plan ──────────────────────────────────────────────────────────
    GenerateTddPlan(ProjectId),
    ExportTddPlan,

    // ── ui ────────────────────────────────────────────────────────────────
    ToggleTheme,

    // ── formal Z ──────────────────────────────────────────────────────────
    SelectFormalRule(FormalRuleOption),
    SchemaCodeChanged(String),
    SchemaNameChanged(String),
    SchemaKindChanged(SchemaKind),
    SchemaStateChanged(String),
    SchemaInvariantsChanged(String),
    SchemaPreconditionsChanged(String),
    SchemaPostconditionsChanged(String),
    SchemaTransitionsChanged(String),
    CreateFormalSchema,
    DeleteFormalSchema(FormalSchemaId, BusinessRuleId, ProjectId),
    GenerateFormalZ(ProjectId),
    ExportFormalZ,

    // ── AI settings ───────────────────────────────────────────────────────
    AiSelectProvider(AiProviderType),
    AiApiKeyChanged(String),
    AiClaudeModelChanged(String),
    AiOllamaUrlChanged(String),
    AiOllamaModelChanged(String),
    AiMinimaxApiKeyChanged(String),
    AiMinimaxModelChanged(String),
    AiSaveConfig,

    // ── AI requests ───────────────────────────────────────────────────────
    AiSuggestScenarios(ProjectId),
    AiDetectAmbiguity(ProjectId, FeatureId),
    AiSuggestStructure(ProjectId),
    AiReviewCoherence(ProjectId),

    // ── AI responses ──────────────────────────────────────────────────────
    AiSuggestionReady(String),
    AiError(String),
    AiClearSuggestion,
}
