use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    enums::ValidationStatus,
    errors::DomainError,
    ids::{BusinessRuleId, FeatureId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessRule {
    id: BusinessRuleId,
    feature_id: FeatureId,
    code: String,
    title: String,
    description: String,
    formal_required: bool,
    status: ValidationStatus,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl BusinessRule {
    pub fn new(
        id: BusinessRuleId,
        feature_id: FeatureId,
        code: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let code = code.into();
        let title = title.into();
        let description = description.into();
        if code.trim().is_empty() {
            return Err(DomainError::EmptyCode);
        }
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        if description.trim().is_empty() {
            return Err(DomainError::EmptyDescription);
        }
        Ok(Self {
            id,
            feature_id,
            code,
            title,
            description,
            formal_required: false,
            status: ValidationStatus::Draft,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn id(&self) -> &BusinessRuleId {
        &self.id
    }

    pub fn feature_id(&self) -> &FeatureId {
        &self.feature_id
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn is_formal_required(&self) -> bool {
        self.formal_required
    }

    pub fn status(&self) -> &ValidationStatus {
        &self.status
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    pub fn mark_as_formal(&mut self, now: DateTime<Utc>) {
        self.formal_required = true;
        self.updated_at = now;
    }

    pub fn unmark_formal(&mut self, now: DateTime<Utc>) {
        self.formal_required = false;
        self.updated_at = now;
    }

    pub fn update_title(
        &mut self,
        title: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        self.title = title;
        self.updated_at = now;
        Ok(())
    }

    pub fn update_description(
        &mut self,
        description: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let description = description.into();
        if description.trim().is_empty() {
            return Err(DomainError::EmptyDescription);
        }
        self.description = description;
        self.updated_at = now;
        Ok(())
    }
}

pub(crate) struct BusinessRuleRow {
    pub(crate) id: BusinessRuleId,
    pub(crate) feature_id: FeatureId,
    pub(crate) code: String,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) formal_required: bool,
    pub(crate) status: super::enums::ValidationStatus,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

impl BusinessRule {
    pub(crate) fn from_db(row: BusinessRuleRow) -> Self {
        Self {
            id: row.id,
            feature_id: row.feature_id,
            code: row.code,
            title: row.title,
            description: row.description,
            formal_required: row.formal_required,
            status: row.status,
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

    fn valid_rule() -> BusinessRule {
        BusinessRule::new(
            BusinessRuleId::new(),
            FeatureId::new(),
            "RN-001",
            "El correo debe ser único",
            "El sistema rechaza registros con correo duplicado",
            now(),
        )
        .unwrap()
    }

    #[test]
    fn rule_rejects_empty_code() {
        let result = BusinessRule::new(
            BusinessRuleId::new(),
            FeatureId::new(),
            "",
            "Título",
            "Descripción",
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyCode);
    }

    #[test]
    fn rule_rejects_empty_title() {
        let result = BusinessRule::new(
            BusinessRuleId::new(),
            FeatureId::new(),
            "RN-001",
            "",
            "Descripción",
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyTitle);
    }

    #[test]
    fn rule_rejects_empty_description() {
        let result = BusinessRule::new(
            BusinessRuleId::new(),
            FeatureId::new(),
            "RN-001",
            "Título",
            "",
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyDescription);
    }

    #[test]
    fn rule_creation_succeeds_with_valid_data() {
        let id = BusinessRuleId::new();
        let feature_id = FeatureId::new();
        let rule = BusinessRule::new(
            id.clone(),
            feature_id.clone(),
            "RN-001",
            "El correo debe ser único",
            "El sistema rechaza correos duplicados",
            now(),
        )
        .unwrap();
        assert_eq!(rule.code(), "RN-001");
        assert_eq!(rule.title(), "El correo debe ser único");
        assert_eq!(rule.id(), &id);
        assert_eq!(rule.feature_id(), &feature_id);
        assert!(!rule.is_formal_required());
        assert_eq!(rule.status(), &ValidationStatus::Draft);
    }

    #[test]
    fn rule_can_be_marked_as_formal() {
        let mut rule = valid_rule();
        rule.mark_as_formal(now());
        assert!(rule.is_formal_required());
    }

    #[test]
    fn rule_can_be_unmarked_as_formal() {
        let mut rule = valid_rule();
        rule.mark_as_formal(now());
        rule.unmark_formal(now());
        assert!(!rule.is_formal_required());
    }

    #[test]
    fn rule_update_description_rejects_empty() {
        let mut rule = valid_rule();
        let result = rule.update_description("", now());
        assert_eq!(result.unwrap_err(), DomainError::EmptyDescription);
    }
}
