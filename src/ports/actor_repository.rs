use anyhow::Result;

use crate::domain::{
    actor::Actor,
    ids::{ActorId, ProjectId},
};

pub trait ActorRepository {
    fn create(&self, actor: &Actor) -> Result<()>;
    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<Actor>>;
    fn delete(&self, id: &ActorId) -> Result<()>;
}
