use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    enums::ActorKind,
    errors::DomainError,
    ids::{ActorId, ProjectId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Actor {
    id: ActorId,
    project_id: ProjectId,
    name: String,
    kind: ActorKind,
    description: String,
    permissions: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Actor {
    pub fn new(
        id: ActorId,
        project_id: ProjectId,
        name: impl Into<String>,
        kind: ActorKind,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        Ok(Self {
            id,
            project_id,
            name,
            kind,
            description: String::new(),
            permissions: String::new(),
            created_at: now,
            updated_at: now,
        })
    }

    pub fn id(&self) -> &ActorId {
        &self.id
    }

    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> &ActorKind {
        &self.kind
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn permissions(&self) -> &str {
        &self.permissions
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    pub fn update_name(
        &mut self,
        name: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        self.name = name;
        self.updated_at = now;
        Ok(())
    }

    pub fn update_description(&mut self, description: impl Into<String>, now: DateTime<Utc>) {
        self.description = description.into();
        self.updated_at = now;
    }

    pub fn update_permissions(&mut self, permissions: impl Into<String>, now: DateTime<Utc>) {
        self.permissions = permissions.into();
        self.updated_at = now;
    }

    pub fn update_kind(&mut self, kind: ActorKind, now: DateTime<Utc>) {
        self.kind = kind;
        self.updated_at = now;
    }
}

pub(crate) struct ActorRow {
    pub(crate) id: ActorId,
    pub(crate) project_id: ProjectId,
    pub(crate) name: String,
    pub(crate) kind: ActorKind,
    pub(crate) description: String,
    pub(crate) permissions: String,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

impl Actor {
    pub(crate) fn from_db(row: ActorRow) -> Self {
        Self {
            id: row.id,
            project_id: row.project_id,
            name: row.name,
            kind: row.kind,
            description: row.description,
            permissions: row.permissions,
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
    fn actor_rejects_empty_name() {
        let result = Actor::new(
            ActorId::new(),
            ProjectId::new(),
            "",
            ActorKind::Person,
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyName);
    }

    #[test]
    fn actor_rejects_whitespace_only_name() {
        let result = Actor::new(
            ActorId::new(),
            ProjectId::new(),
            "  ",
            ActorKind::Person,
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyName);
    }

    #[test]
    fn actor_creation_succeeds_with_valid_data() {
        let actor_id = ActorId::new();
        let project_id = ProjectId::new();
        let actor = Actor::new(
            actor_id.clone(),
            project_id.clone(),
            "Cliente",
            ActorKind::Person,
            now(),
        )
        .unwrap();
        assert_eq!(actor.name(), "Cliente");
        assert_eq!(actor.id(), &actor_id);
        assert_eq!(actor.project_id(), &project_id);
        assert_eq!(actor.kind(), &ActorKind::Person);
    }

    #[test]
    fn actor_update_name_rejects_empty() {
        let mut actor = Actor::new(
            ActorId::new(),
            ProjectId::new(),
            "Cliente",
            ActorKind::Person,
            now(),
        )
        .unwrap();
        let result = actor.update_name("", now());
        assert_eq!(result.unwrap_err(), DomainError::EmptyName);
        assert_eq!(actor.name(), "Cliente");
    }

    #[test]
    fn actor_can_be_external_system() {
        let actor = Actor::new(
            ActorId::new(),
            ProjectId::new(),
            "Sistema de pagos",
            ActorKind::ExternalSystem,
            now(),
        )
        .unwrap();
        assert_eq!(actor.kind(), &ActorKind::ExternalSystem);
    }
}
