use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    enums::ExampleKind,
    errors::DomainError,
    ids::{BusinessRuleId, ExampleId},
};

pub struct ExampleInput {
    pub kind: ExampleKind,
    pub title: String,
    pub context: String,
    pub action: String,
    pub expected_result: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Example {
    id: ExampleId,
    rule_id: BusinessRuleId,
    kind: ExampleKind,
    title: String,
    context: String,
    action: String,
    expected_result: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Example {
    pub fn new(
        id: ExampleId,
        rule_id: BusinessRuleId,
        input: ExampleInput,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        if input.title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        Ok(Self {
            id,
            rule_id,
            kind: input.kind,
            title: input.title,
            context: input.context,
            action: input.action,
            expected_result: input.expected_result,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn id(&self) -> &ExampleId {
        &self.id
    }

    pub fn rule_id(&self) -> &BusinessRuleId {
        &self.rule_id
    }

    pub fn kind(&self) -> &ExampleKind {
        &self.kind
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn context(&self) -> &str {
        &self.context
    }

    pub fn action(&self) -> &str {
        &self.action
    }

    pub fn expected_result(&self) -> &str {
        &self.expected_result
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    pub fn update_context(&mut self, context: impl Into<String>, now: DateTime<Utc>) {
        self.context = context.into();
        self.updated_at = now;
    }

    pub fn update_action(&mut self, action: impl Into<String>, now: DateTime<Utc>) {
        self.action = action.into();
        self.updated_at = now;
    }

    pub fn update_expected_result(
        &mut self,
        expected_result: impl Into<String>,
        now: DateTime<Utc>,
    ) {
        self.expected_result = expected_result.into();
        self.updated_at = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    #[test]
    fn example_rejects_empty_title() {
        let result = Example::new(
            ExampleId::new(),
            BusinessRuleId::new(),
            ExampleInput {
                kind: ExampleKind::HappyPath,
                title: String::new(),
                context: "contexto".to_owned(),
                action: "acción".to_owned(),
                expected_result: "resultado".to_owned(),
            },
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyTitle);
    }

    #[test]
    fn example_creation_succeeds_with_valid_data() {
        let id = ExampleId::new();
        let rule_id = BusinessRuleId::new();
        let example = Example::new(
            id.clone(),
            rule_id.clone(),
            ExampleInput {
                kind: ExampleKind::HappyPath,
                title: "Registro exitoso".to_owned(),
                context: "el técnico no existe".to_owned(),
                action: "se registra con correo válido".to_owned(),
                expected_result: "el técnico queda registrado".to_owned(),
            },
            now(),
        )
        .unwrap();
        assert_eq!(example.title(), "Registro exitoso");
        assert_eq!(example.kind(), &ExampleKind::HappyPath);
        assert_eq!(example.id(), &id);
        assert_eq!(example.rule_id(), &rule_id);
    }
}
