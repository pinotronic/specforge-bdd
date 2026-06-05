use anyhow::Result;

use crate::domain::{
    ids::ProjectId,
    project::{Project, ProjectSummary},
};

pub trait ProjectRepository {
    fn create(&self, project: &Project) -> Result<()>;
    fn update(&self, project: &Project) -> Result<()>;
    fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>>;
    fn list_recent(&self, limit: usize) -> Result<Vec<ProjectSummary>>;
    fn delete(&self, id: &ProjectId) -> Result<()>;
}
