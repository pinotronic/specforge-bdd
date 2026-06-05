use anyhow::Result;

use crate::domain::{
    formal_schema::FormalSchema,
    ids::{BusinessRuleId, FormalSchemaId},
};

pub trait FormalSchemaRepository {
    fn create(&self, schema: &FormalSchema) -> Result<()>;
    fn list_by_rule(&self, rule_id: &BusinessRuleId) -> Result<Vec<FormalSchema>>;
    fn delete(&self, id: &FormalSchemaId) -> Result<()>;
}
