use chrono::{DateTime, Utc};

use crate::domain::{
    enums::{NfCategory, TaskPriority},
    errors::DomainError,
    ids::{NfRequirementId, ProjectId},
};

#[derive(Debug, Clone)]
pub struct NfRequirement {
    id: NfRequirementId,
    project_id: ProjectId,
    category: NfCategory,
    description: String,
    acceptance_criteria: String,
    priority: TaskPriority,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl NfRequirement {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: NfRequirementId,
        project_id: ProjectId,
        category: NfCategory,
        description: impl Into<String>,
        acceptance_criteria: impl Into<String>,
        priority: TaskPriority,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let description = description.into();
        if description.trim().is_empty() {
            return Err(DomainError::EmptyDescription);
        }
        Ok(Self {
            id,
            project_id,
            category,
            description,
            acceptance_criteria: acceptance_criteria.into(),
            priority,
            created_at,
            updated_at,
        })
    }

    pub fn id(&self) -> &NfRequirementId {
        &self.id
    }

    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    pub fn category(&self) -> &NfCategory {
        &self.category
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn acceptance_criteria(&self) -> &str {
        &self.acceptance_criteria
    }

    pub fn priority(&self) -> &TaskPriority {
        &self.priority
    }

    pub fn created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }

    pub fn updated_at(&self) -> &DateTime<Utc> {
        &self.updated_at
    }
}
