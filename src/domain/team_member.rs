use chrono::{DateTime, Utc};

use crate::domain::{
    enums::TeamRole,
    errors::DomainError,
    ids::{ProjectId, TeamMemberId},
};

#[derive(Debug, Clone)]
pub struct TeamMember {
    id: TeamMemberId,
    project_id: ProjectId,
    name: String,
    role: TeamRole,
    email: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TeamMember {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: TeamMemberId,
        project_id: ProjectId,
        name: impl Into<String>,
        role: TeamRole,
        email: impl Into<String>,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        Ok(Self {
            id,
            project_id,
            name,
            role,
            email: email.into(),
            created_at,
            updated_at,
        })
    }

    pub fn id(&self) -> &TeamMemberId {
        &self.id
    }

    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn role(&self) -> &TeamRole {
        &self.role
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }

    pub fn updated_at(&self) -> &DateTime<Utc> {
        &self.updated_at
    }
}
