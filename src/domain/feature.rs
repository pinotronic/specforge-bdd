use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    enums::ValidationStatus,
    errors::DomainError,
    ids::{ActorId, FeatureId, ProjectId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    id: FeatureId,
    project_id: ProjectId,
    code: String,
    title: String,
    description: String,
    actor_id: Option<ActorId>,
    expected_result: String,
    status: ValidationStatus,
    display_order: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Feature {
    pub fn new(
        id: FeatureId,
        project_id: ProjectId,
        code: impl Into<String>,
        title: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let code = code.into();
        let title = title.into();
        if code.trim().is_empty() {
            return Err(DomainError::EmptyCode);
        }
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        Ok(Self {
            id,
            project_id,
            code,
            title,
            description: String::new(),
            actor_id: None,
            expected_result: String::new(),
            status: ValidationStatus::Draft,
            display_order: 0,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn id(&self) -> &FeatureId {
        &self.id
    }

    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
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

    pub fn actor_id(&self) -> Option<&ActorId> {
        self.actor_id.as_ref()
    }

    pub fn expected_result(&self) -> &str {
        &self.expected_result
    }

    pub fn status(&self) -> &ValidationStatus {
        &self.status
    }

    pub fn display_order(&self) -> i64 {
        self.display_order
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    pub fn assign_actor(&mut self, actor_id: ActorId, now: DateTime<Utc>) {
        self.actor_id = Some(actor_id);
        self.updated_at = now;
    }

    pub fn unassign_actor(&mut self, now: DateTime<Utc>) {
        self.actor_id = None;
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

    pub fn update_code(
        &mut self,
        code: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let code = code.into();
        if code.trim().is_empty() {
            return Err(DomainError::EmptyCode);
        }
        self.code = code;
        self.updated_at = now;
        Ok(())
    }

    pub fn update_description(&mut self, description: impl Into<String>, now: DateTime<Utc>) {
        self.description = description.into();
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

    pub fn set_display_order(&mut self, display_order: i64, now: DateTime<Utc>) {
        self.display_order = display_order;
        self.updated_at = now;
    }
}

pub(crate) struct FeatureRow {
    pub(crate) id: FeatureId,
    pub(crate) project_id: ProjectId,
    pub(crate) code: String,
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) actor_id: Option<ActorId>,
    pub(crate) expected_result: String,
    pub(crate) status: super::enums::ValidationStatus,
    pub(crate) display_order: i64,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

impl Feature {
    pub(crate) fn from_db(row: FeatureRow) -> Self {
        Self {
            id: row.id,
            project_id: row.project_id,
            code: row.code,
            title: row.title,
            description: row.description,
            actor_id: row.actor_id,
            expected_result: row.expected_result,
            status: row.status,
            display_order: row.display_order,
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

    #[test]
    fn feature_rejects_empty_title() {
        let result = Feature::new(FeatureId::new(), ProjectId::new(), "FUN-001", "", now());
        assert_eq!(result.unwrap_err(), DomainError::EmptyTitle);
    }

    #[test]
    fn feature_rejects_empty_code() {
        let result = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "",
            "Registro de técnicos",
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyCode);
    }

    #[test]
    fn feature_rejects_whitespace_only_code() {
        let result = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "  ",
            "Registro de técnicos",
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyCode);
    }

    #[test]
    fn feature_creation_succeeds_with_valid_data() {
        let id = FeatureId::new();
        let project_id = ProjectId::new();
        let feature = Feature::new(
            id.clone(),
            project_id.clone(),
            "FUN-001",
            "Registro de técnicos",
            now(),
        )
        .unwrap();
        assert_eq!(feature.code(), "FUN-001");
        assert_eq!(feature.title(), "Registro de técnicos");
        assert_eq!(feature.id(), &id);
        assert_eq!(feature.project_id(), &project_id);
        assert!(feature.actor_id().is_none());
        assert_eq!(feature.status(), &ValidationStatus::Draft);
    }

    #[test]
    fn feature_update_title_rejects_empty() {
        let mut feature = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "FUN-001",
            "Título original",
            now(),
        )
        .unwrap();
        let result = feature.update_title("", now());
        assert_eq!(result.unwrap_err(), DomainError::EmptyTitle);
        assert_eq!(feature.title(), "Título original");
    }

    #[test]
    fn feature_assign_actor_sets_actor_id() {
        let mut feature = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "FUN-001",
            "Registro",
            now(),
        )
        .unwrap();
        let actor_id = ActorId::new();
        feature.assign_actor(actor_id.clone(), now());
        assert_eq!(feature.actor_id(), Some(&actor_id));
    }

    #[test]
    fn feature_unassign_actor_clears_actor_id() {
        let actor_id = ActorId::new();
        let mut feature = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "FUN-001",
            "Registro",
            now(),
        )
        .unwrap();
        feature.assign_actor(actor_id, now());
        feature.unassign_actor(now());
        assert!(feature.actor_id().is_none());
    }

    #[test]
    fn feature_update_code_accepts_new_value() {
        let mut feature = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "FUN-001",
            "Registro",
            now(),
        )
        .unwrap();
        feature.update_code("FUN-XYZ", now()).unwrap();
        assert_eq!(feature.code(), "FUN-XYZ");
    }

    #[test]
    fn feature_update_code_rejects_empty() {
        let mut feature = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "FUN-001",
            "Registro",
            now(),
        )
        .unwrap();
        let err = feature.update_code("", now()).unwrap_err();
        assert_eq!(err, DomainError::EmptyCode);
        assert_eq!(feature.code(), "FUN-001");
    }

    #[test]
    fn feature_update_code_rejects_whitespace() {
        let mut feature = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "FUN-001",
            "Registro",
            now(),
        )
        .unwrap();
        let err = feature.update_code("   ", now()).unwrap_err();
        assert_eq!(err, DomainError::EmptyCode);
    }

    #[test]
    fn feature_set_display_order_updates_field() {
        let mut feature = Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "FUN-001",
            "Registro",
            now(),
        )
        .unwrap();
        assert_eq!(feature.display_order(), 0);
        feature.set_display_order(42, now());
        assert_eq!(feature.display_order(), 42);
    }
}
