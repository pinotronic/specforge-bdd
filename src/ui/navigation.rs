use specforge_bdd::domain::ids::{FeatureId, ProjectId};

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    Home,
    NewProject,
    ProjectInfo(ProjectId),
    Actors(ProjectId),
    Features(ProjectId),
    Rules(ProjectId, FeatureId),
    ScenarioReview(ProjectId),
    TddPlan(ProjectId),
    FormalSpec(ProjectId),
    AiSettings,
    Team(ProjectId),
    Analysis(ProjectId),
    Design(ProjectId),
    Tasks(ProjectId),
    Validation(ProjectId),
    Audit(ProjectId),
    Deployment(ProjectId),
}
