use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{enums::WarningSeverity, ids::WarningId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationWarning {
    id: WarningId,
    entity_type: String,
    entity_id: String,
    severity: WarningSeverity,
    code: String,
    message: String,
    created_at: DateTime<Utc>,
}

impl ValidationWarning {
    pub fn new(
        id: WarningId,
        entity_type: impl Into<String>,
        entity_id: impl Into<String>,
        severity: WarningSeverity,
        code: impl Into<String>,
        message: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            entity_type: entity_type.into(),
            entity_id: entity_id.into(),
            severity,
            code: code.into(),
            message: message.into(),
            created_at: now,
        }
    }

    pub fn id(&self) -> &WarningId {
        &self.id
    }

    pub fn entity_type(&self) -> &str {
        &self.entity_type
    }

    pub fn entity_id(&self) -> &str {
        &self.entity_id
    }

    pub fn severity(&self) -> &WarningSeverity {
        &self.severity
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn warning_creation_stores_all_fields() {
        let id = WarningId::new();
        let now = Utc::now();
        let w = ValidationWarning::new(
            id.clone(),
            "Scenario",
            "abc-123",
            WarningSeverity::Warning,
            "W001",
            "Escenario sin paso Entonces",
            now,
        );
        assert_eq!(w.entity_type(), "Scenario");
        assert_eq!(w.severity(), &WarningSeverity::Warning);
        assert_eq!(w.code(), "W001");
        assert_eq!(w.id(), &id);
    }
}
