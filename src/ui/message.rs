use specforge_bdd::domain::{enums::SpecificationLevel, ids::ProjectId};

#[derive(Debug, Clone)]
pub enum Message {
    GoToHome,
    GoToNewProject,
    OpenProject(ProjectId),
    RequestDeleteProject(ProjectId),
    ConfirmDeleteProject(ProjectId),
    CancelDelete,

    FormNameChanged(String),
    FormLevelChanged(SpecificationLevel),
    CreateProject,
}
