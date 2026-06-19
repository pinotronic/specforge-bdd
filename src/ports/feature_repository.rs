use anyhow::Result;

use crate::domain::{
    feature::Feature,
    ids::{FeatureId, ProjectId},
};

pub trait FeatureRepository {
    fn create(&self, feature: &Feature) -> Result<()>;
    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<Feature>>;
    fn update(&self, feature: &Feature) -> Result<()>;
    fn reorder(&self, project_id: &ProjectId, ordered_ids: &[FeatureId]) -> Result<()>;
    fn delete(&self, id: &FeatureId) -> Result<()>;
}
