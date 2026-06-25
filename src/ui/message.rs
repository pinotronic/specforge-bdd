use specforge_bdd::domain::{
    enums::{
        ActorKind, NfCategory, RiskLevel, SchemaKind, SdlcStage, SpecificationLevel, TaskPriority,
        TaskStatus, TeamRole,
    },
    ids::{
        ActorId, BusinessRuleId, FeatureId, FormalSchemaId, NfRequirementId, ProjectId, RiskItemId,
        TaskId, TeamMemberId,
    },
};

#[derive(Debug, Clone, PartialEq)]
pub enum StageFilter {
    All,
    Stage(SdlcStage),
}

impl std::fmt::Display for StageFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::All => write!(f, "Todas las etapas"),
            Self::Stage(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum StatusFilter {
    All,
    Status(TaskStatus),
}

impl std::fmt::Display for StatusFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::All => write!(f, "Todos los estados"),
            Self::Status(s) => write!(f, "{s}"),
        }
    }
}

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
    FeatureDescriptionAction(iced::widget::text_editor::Action),
    CreateFeature(ProjectId),
    DeleteFeature(FeatureId, ProjectId),
    MoveFeatureUp(FeatureId, ProjectId),
    MoveFeatureDown(FeatureId, ProjectId),
    StartEditFeature(FeatureId, ProjectId),
    EditFeatureCodeChanged(String),
    EditFeatureTitleChanged(String),
    EditFeatureDescriptionAction(iced::widget::text_editor::Action),
    SaveFeatureEdit(ProjectId),
    CancelFeatureEdit,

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
    AiSuggestFeatureTitle(ProjectId),
    AiApplyFeatureTitleSuggestion(String),
    AiSuggestFeatureDescription(ProjectId),
    AiApplyFeatureDescriptionSuggestion(String),
    AiSuggestRuleImprovement(ProjectId, FeatureId),
    AiApplyRuleImprovement { title: String, description: String },

    // ── AI responses ──────────────────────────────────────────────────────
    AiSuggestionReady(String),
    AiRuleImprovementReady(String),
    AiError(String),
    AiClearSuggestion,

    // ── team ──────────────────────────────────────────────────────────────
    GoToTeam(ProjectId),
    TeamMemberNameChanged(String),
    TeamMemberRoleChanged(TeamRole),
    TeamMemberEmailChanged(String),
    CreateTeamMember(ProjectId),
    DeleteTeamMember(TeamMemberId, ProjectId),

    // ── analysis ──────────────────────────────────────────────────────────
    GoToAnalysis(ProjectId),
    NfDescChanged(String),
    NfCategoryChanged(NfCategory),
    NfCriteriaChanged(String),
    NfPriorityChanged(TaskPriority),
    CreateNfReq(ProjectId),
    DeleteNfReq(NfRequirementId, ProjectId),
    RiskDescChanged(String),
    RiskProbChanged(RiskLevel),
    RiskImpactChanged(RiskLevel),
    RiskMitigationChanged(String),
    CreateRiskItem(ProjectId),
    DeleteRiskItem(RiskItemId, ProjectId),

    // ── design ────────────────────────────────────────────────────────────
    GoToDesign(ProjectId),
    AnalyzePatterns(ProjectId),
    ExportDesignPatterns,
    ExportSolidReview,

    // ── tasks / backlog ───────────────────────────────────────────────────
    GoToTasks(ProjectId),
    SeedBacklog(ProjectId),
    UpdateTaskStatus(TaskId, TaskStatus),
    DeleteTask(TaskId, ProjectId),
    BacklogStageFilterChanged(StageFilter),
    BacklogStatusFilterChanged(StatusFilter),
    ExportBacklogJson,

    // ── validation ────────────────────────────────────────────────────────
    GoToValidation(ProjectId),
    ExportValidation,

    // ── audit ─────────────────────────────────────────────────────────────
    GoToAudit(ProjectId),
    GenerateSolidReview(ProjectId),

    // ── deployment ────────────────────────────────────────────────────────
    GoToDeployment(ProjectId),
    ExportFullPackage,
}
