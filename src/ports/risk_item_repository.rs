use anyhow::Result;

use crate::domain::{
    ids::{ProjectId, RiskItemId},
    risk_item::RiskItem,
};

pub trait RiskItemRepository {
    fn create(&self, item: &RiskItem) -> Result<()>;
    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<RiskItem>>;
    fn delete(&self, id: &RiskItemId) -> Result<()>;
}
