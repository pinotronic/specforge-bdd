use anyhow::Result;

use crate::domain::{
    ids::{NfRequirementId, ProjectId},
    nf_requirement::NfRequirement,
};

pub trait NfRequirementRepository {
    fn create(&self, req: &NfRequirement) -> Result<()>;
    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<NfRequirement>>;
    fn delete(&self, id: &NfRequirementId) -> Result<()>;
}
