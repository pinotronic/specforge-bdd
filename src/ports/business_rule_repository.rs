use anyhow::Result;

use crate::domain::{
    business_rule::BusinessRule,
    ids::{BusinessRuleId, FeatureId},
};

pub trait BusinessRuleRepository {
    fn create(&self, rule: &BusinessRule) -> Result<()>;
    fn list_by_feature(&self, feature_id: &FeatureId) -> Result<Vec<BusinessRule>>;
    fn delete(&self, id: &BusinessRuleId) -> Result<()>;
    fn set_formal(&self, id: &BusinessRuleId, formal: bool) -> Result<()>;
}
