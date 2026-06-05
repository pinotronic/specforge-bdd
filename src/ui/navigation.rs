use specforge_bdd::domain::ids::ProjectId;

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    Home,
    NewProject,
    ProjectDetail(ProjectId),
}
