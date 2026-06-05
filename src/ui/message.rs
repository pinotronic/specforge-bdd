use specforge_bdd::domain::{
    enums::{ActorKind, SchemaKind, SpecificationLevel},
    ids::{ActorId, BusinessRuleId, FeatureId, FormalSchemaId, ProjectId},
};

use crate::ui::screens::formal_spec::FormalRuleOption;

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
}
