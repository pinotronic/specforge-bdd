use anyhow::Result;

use crate::domain::{
    feature::Feature,
    ids::{FeatureId, ProjectId},
};

pub trait FeatureRepository {
    fn create(&self, feature: &Feature) -> Result<()>;
    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<Feature>>;
    fn delete(&self, id: &FeatureId) -> Result<()>;
}
