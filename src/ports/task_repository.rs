use anyhow::Result;

use crate::domain::{
    enums::TaskStatus,
    ids::{ProjectId, TaskId},
    task::Task,
};

pub trait TaskRepository {
    fn create(&self, task: &Task) -> Result<()>;
    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<Task>>;
    fn update_status(&self, id: &TaskId, status: &TaskStatus) -> Result<()>;
    fn delete(&self, id: &TaskId) -> Result<()>;
}
