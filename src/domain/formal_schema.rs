use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    enums::SchemaKind,
    errors::DomainError,
    ids::{BusinessRuleId, FormalSchemaId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormalSchema {
    id: FormalSchemaId,
    rule_id: BusinessRuleId,
    code: String,
    name: String,
    schema_kind: SchemaKind,
    state_definition: String,
    invariants: String,
    preconditions: String,
    postconditions: String,
    transitions: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl FormalSchema {
    pub fn new(
        id: FormalSchemaId,
        rule_id: BusinessRuleId,
        code: impl Into<String>,
        name: impl Into<String>,
        schema_kind: SchemaKind,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let code = code.into();
        let name = name.into();
        if code.trim().is_empty() {
            return Err(DomainError::EmptyCode);
        }
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        Ok(Self {
            id,
            rule_id,
            code,
            name,
            schema_kind,
            state_definition: String::new(),
            invariants: String::new(),
            preconditions: String::new(),
            postconditions: String::new(),
            transitions: String::new(),
            created_at: now,
            updated_at: now,
        })
    }

    pub fn id(&self) -> &FormalSchemaId {
        &self.id
    }

    pub fn rule_id(&self) -> &BusinessRuleId {
        &self.rule_id
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn schema_kind(&self) -> &SchemaKind {
        &self.schema_kind
    }

    pub fn state_definition(&self) -> &str {
        &self.state_definition
    }

    pub fn invariants(&self) -> &str {
        &self.invariants
    }

    pub fn preconditions(&self) -> &str {
        &self.preconditions
    }

    pub fn postconditions(&self) -> &str {
        &self.postconditions
    }

    pub fn transitions(&self) -> &str {
        &self.transitions
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    pub fn set_state_definition(&mut self, v: impl Into<String>, now: DateTime<Utc>) {
        self.state_definition = v.into();
        self.updated_at = now;
    }

    pub fn set_invariants(&mut self, v: impl Into<String>, now: DateTime<Utc>) {
        self.invariants = v.into();
        self.updated_at = now;
    }

    pub fn set_preconditions(&mut self, v: impl Into<String>, now: DateTime<Utc>) {
        self.preconditions = v.into();
        self.updated_at = now;
    }

    pub fn set_postconditions(&mut self, v: impl Into<String>, now: DateTime<Utc>) {
        self.postconditions = v.into();
        self.updated_at = now;
    }

    pub fn set_transitions(&mut self, v: impl Into<String>, now: DateTime<Utc>) {
        self.transitions = v.into();
        self.updated_at = now;
    }

    pub fn has_invariants(&self) -> bool {
        !self.invariants.is_empty()
    }

    pub fn has_operations_defined(&self) -> bool {
        !self.preconditions.is_empty() || !self.postconditions.is_empty()
    }
}

pub(crate) struct FormalSchemaRow {
    pub(crate) id: FormalSchemaId,
    pub(crate) rule_id: BusinessRuleId,
    pub(crate) code: String,
    pub(crate) name: String,
    pub(crate) schema_kind: SchemaKind,
    pub(crate) state_definition: String,
    pub(crate) invariants: String,
    pub(crate) preconditions: String,
    pub(crate) postconditions: String,
    pub(crate) transitions: String,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

impl FormalSchema {
    pub(crate) fn from_db(row: FormalSchemaRow) -> Self {
        Self {
            id: row.id,
            rule_id: row.rule_id,
            code: row.code,
            name: row.name,
            schema_kind: row.schema_kind,
            state_definition: row.state_definition,
            invariants: row.invariants,
            preconditions: row.preconditions,
            postconditions: row.postconditions,
            transitions: row.transitions,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    fn valid_schema() -> FormalSchema {
        FormalSchema::new(
            FormalSchemaId::new(),
            BusinessRuleId::new(),
            "ES-001",
            "Estado del pedido",
            SchemaKind::State,
            now(),
        )
        .unwrap()
    }

    #[test]
    fn rejects_empty_code() {
        let result = FormalSchema::new(
            FormalSchemaId::new(),
            BusinessRuleId::new(),
            "",
            "Nombre",
            SchemaKind::State,
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyCode);
    }

    #[test]
    fn rejects_empty_name() {
        let result = FormalSchema::new(
            FormalSchemaId::new(),
            BusinessRuleId::new(),
            "ES-001",
            "",
            SchemaKind::State,
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyName);
    }

    #[test]
    fn creation_succeeds() {
        let id = FormalSchemaId::new();
        let rule_id = BusinessRuleId::new();
        let schema = FormalSchema::new(
            id.clone(),
            rule_id.clone(),
            "ES-001",
            "Estado del pedido",
            SchemaKind::State,
            now(),
        )
        .unwrap();
        assert_eq!(schema.code(), "ES-001");
        assert_eq!(schema.name(), "Estado del pedido");
        assert_eq!(schema.id(), &id);
        assert_eq!(schema.rule_id(), &rule_id);
        assert_eq!(schema.schema_kind(), &SchemaKind::State);
    }

    #[test]
    fn state_schema_default_has_no_invariants() {
        let schema = valid_schema();
        assert!(!schema.has_invariants());
    }

    #[test]
    fn has_invariants_after_setting() {
        let mut schema = valid_schema();
        schema.set_invariants("El stock no puede ser negativo", now());
        assert!(schema.has_invariants());
    }

    #[test]
    fn has_operations_defined_after_setting_preconditions() {
        let mut schema = valid_schema();
        assert!(!schema.has_operations_defined());
        schema.set_preconditions("El pedido existe", now());
        assert!(schema.has_operations_defined());
    }
}
