use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{enums::SpecificationLevel, errors::DomainError, ids::ProjectId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    id: ProjectId,
    name: String,
    description: String,
    objective: String,
    scope: String,
    exclusions: String,
    specification_level: SpecificationLevel,
    version: u32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Project {
    pub fn new(
        id: ProjectId,
        name: impl Into<String>,
        specification_level: SpecificationLevel,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        Ok(Self {
            id,
            name,
            description: String::new(),
            objective: String::new(),
            scope: String::new(),
            exclusions: String::new(),
            specification_level,
            version: 1,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn id(&self) -> &ProjectId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn objective(&self) -> &str {
        &self.objective
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }

    pub fn exclusions(&self) -> &str {
        &self.exclusions
    }

    pub fn specification_level(&self) -> &SpecificationLevel {
        &self.specification_level
    }

    pub fn version(&self) -> u32 {
        self.version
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

    pub fn update_objective(&mut self, objective: impl Into<String>, now: DateTime<Utc>) {
        self.objective = objective.into();
        self.updated_at = now;
    }

    pub fn update_scope(&mut self, scope: impl Into<String>, now: DateTime<Utc>) {
        self.scope = scope.into();
        self.updated_at = now;
    }

    pub fn update_exclusions(&mut self, exclusions: impl Into<String>, now: DateTime<Utc>) {
        self.exclusions = exclusions.into();
        self.updated_at = now;
    }

    pub fn update_specification_level(&mut self, level: SpecificationLevel, now: DateTime<Utc>) {
        self.specification_level = level;
        self.updated_at = now;
    }

    pub fn bump_version(&mut self, now: DateTime<Utc>) {
        self.version += 1;
        self.updated_at = now;
    }
}

/// Data transfer struct used by infrastructure to reconstruct a Project from the database.
/// Only accessible within the crate; external consumers must use `Project::new`.
pub(crate) struct ProjectRow {
    pub(crate) id: ProjectId,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) objective: String,
    pub(crate) scope: String,
    pub(crate) exclusions: String,
    pub(crate) specification_level: SpecificationLevel,
    pub(crate) version: u32,
    pub(crate) created_at: DateTime<Utc>,
    pub(crate) updated_at: DateTime<Utc>,
}

impl Project {
    pub(crate) fn from_db(row: ProjectRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            description: row.description,
            objective: row.objective,
            scope: row.scope,
            exclusions: row.exclusions,
            specification_level: row.specification_level,
            version: row.version,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProjectSummary {
    pub id: ProjectId,
    pub name: String,
    pub specification_level: SpecificationLevel,
    pub version: u32,
    pub updated_at: DateTime<Utc>,
}

impl From<&Project> for ProjectSummary {
    fn from(p: &Project) -> Self {
        Self {
            id: p.id.clone(),
            name: p.name.clone(),
            specification_level: p.specification_level.clone(),
            version: p.version,
            updated_at: p.updated_at,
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
    fn project_rejects_empty_name() {
        let id = ProjectId::new();
        let result = Project::new(id, "", SpecificationLevel::Basic, now());
        assert_eq!(result.unwrap_err(), DomainError::EmptyName);
    }

    #[test]
    fn project_rejects_whitespace_only_name() {
        let id = ProjectId::new();
        let result = Project::new(id, "   ", SpecificationLevel::Basic, now());
        assert_eq!(result.unwrap_err(), DomainError::EmptyName);
    }

    #[test]
    fn project_creation_succeeds_with_valid_name() {
        let id = ProjectId::new();
        let result = Project::new(
            id.clone(),
            "Agenda médica",
            SpecificationLevel::Basic,
            now(),
        );
        assert!(result.is_ok());
        let project = result.unwrap();
        assert_eq!(project.name(), "Agenda médica");
        assert_eq!(project.id(), &id);
        assert_eq!(project.version(), 1);
    }

    #[test]
    fn project_starts_with_empty_optional_fields() {
        let project =
            Project::new(ProjectId::new(), "Test", SpecificationLevel::Basic, now()).unwrap();
        assert!(project.description().is_empty());
        assert!(project.objective().is_empty());
        assert!(project.scope().is_empty());
        assert!(project.exclusions().is_empty());
    }

    #[test]
    fn project_update_name_rejects_empty() {
        let mut project = Project::new(
            ProjectId::new(),
            "Original",
            SpecificationLevel::Basic,
            now(),
        )
        .unwrap();
        let result = project.update_name("", now());
        assert_eq!(result.unwrap_err(), DomainError::EmptyName);
        assert_eq!(project.name(), "Original");
    }

    #[test]
    fn project_update_name_succeeds() {
        let mut project = Project::new(
            ProjectId::new(),
            "Original",
            SpecificationLevel::Basic,
            now(),
        )
        .unwrap();
        project.update_name("Nuevo nombre", now()).unwrap();
        assert_eq!(project.name(), "Nuevo nombre");
    }

    #[test]
    fn project_bump_version_increments() {
        let mut project =
            Project::new(ProjectId::new(), "Test", SpecificationLevel::Basic, now()).unwrap();
        assert_eq!(project.version(), 1);
        project.bump_version(now());
        assert_eq!(project.version(), 2);
    }

    #[test]
    fn project_summary_derives_from_project() {
        let project = Project::new(
            ProjectId::new(),
            "Agenda",
            SpecificationLevel::Intermediate,
            now(),
        )
        .unwrap();
        let summary = ProjectSummary::from(&project);
        assert_eq!(summary.name, "Agenda");
        assert_eq!(summary.version, 1);
    }
}
