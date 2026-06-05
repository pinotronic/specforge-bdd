use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    enums::SpecificationLevel,
    ids::ProjectId,
    project::{Project, ProjectRow, ProjectSummary},
};
use crate::ports::project_repository::ProjectRepository;

pub struct SqliteProjectRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteProjectRepository {
    pub fn new(conn: Arc<Mutex<rusqlite::Connection>>) -> Self {
        Self { conn }
    }
}

// ── serialization helpers ────────────────────────────────────────────────────

fn spec_level_to_db(level: &SpecificationLevel) -> &'static str {
    match level {
        SpecificationLevel::Basic => "Basic",
        SpecificationLevel::Intermediate => "Intermediate",
        SpecificationLevel::Formal => "Formal",
    }
}

fn spec_level_from_db(s: &str) -> Result<SpecificationLevel> {
    match s {
        "Basic" => Ok(SpecificationLevel::Basic),
        "Intermediate" => Ok(SpecificationLevel::Intermediate),
        "Formal" => Ok(SpecificationLevel::Formal),
        other => anyhow::bail!("Unknown specification_level value: '{other}'"),
    }
}

fn parse_datetime(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .with_context(|| format!("Invalid timestamp: '{s}'"))
}

// ── ProjectRepository impl ───────────────────────────────────────────────────

impl ProjectRepository for SqliteProjectRepository {
    fn create(&self, project: &Project) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO projects
                (id, name, description, objective, scope, exclusions,
                 specification_level, version, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                project.id().to_string(),
                project.name(),
                project.description(),
                project.objective(),
                project.scope(),
                project.exclusions(),
                spec_level_to_db(project.specification_level()),
                project.version() as i64,
                project.created_at().to_rfc3339(),
                project.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn update(&self, project: &Project) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute(
            "UPDATE projects SET
                name=?1, description=?2, objective=?3, scope=?4, exclusions=?5,
                specification_level=?6, version=?7, updated_at=?8
             WHERE id=?9",
            params![
                project.name(),
                project.description(),
                project.objective(),
                project.scope(),
                project.exclusions(),
                spec_level_to_db(project.specification_level()),
                project.version() as i64,
                project.updated_at().to_rfc3339(),
                project.id().to_string(),
            ],
        )?;
        if rows == 0 {
            anyhow::bail!("Project not found: {}", project.id());
        }
        Ok(())
    }

    fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let id_str = id.to_string();

        let result = conn.query_row(
            "SELECT id, name, description, objective, scope, exclusions,
                    specification_level, version, created_at, updated_at
             FROM projects WHERE id=?1",
            params![id_str],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, i64>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                ))
            },
        );

        match result {
            Ok((id, name, desc, obj, scope, excl, level, version, created, updated)) => {
                let project = Project::from_db(ProjectRow {
                    id: id.parse().context("Invalid project id in DB")?,
                    name,
                    description: desc,
                    objective: obj,
                    scope,
                    exclusions: excl,
                    specification_level: spec_level_from_db(&level)?,
                    version: version as u32,
                    created_at: parse_datetime(&created)?,
                    updated_at: parse_datetime(&updated)?,
                });
                Ok(Some(project))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn list_recent(&self, limit: usize) -> Result<Vec<ProjectSummary>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, name, specification_level, version, updated_at
             FROM projects
             ORDER BY updated_at DESC
             LIMIT ?1",
        )?;
        let summaries: Vec<ProjectSummary> = stmt
            .query_map(params![limit as i64], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(|(id, name, level, version, updated)| {
                let id: ProjectId = id.parse().ok()?;
                let specification_level = spec_level_from_db(&level).ok()?;
                let updated_at = parse_datetime(&updated).ok()?;
                Some(ProjectSummary {
                    id,
                    name,
                    specification_level,
                    version: version as u32,
                    updated_at,
                })
            })
            .collect();
        Ok(summaries)
    }

    fn delete(&self, id: &ProjectId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute("DELETE FROM projects WHERE id=?1", params![id.to_string()])?;
        if rows == 0 {
            anyhow::bail!("Project not found: {id}");
        }
        Ok(())
    }
}

// ── integration tests ────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{enums::SpecificationLevel, ids::ProjectId, project::Project};
    use crate::infrastructure::database::{connection, migrations};
    use chrono::Utc;

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    fn setup() -> SqliteProjectRepository {
        let conn = connection::open_in_memory().expect("in-memory connection");
        migrations::run(&conn).expect("migrations");
        SqliteProjectRepository::new(Arc::new(Mutex::new(conn)))
    }

    fn make_project(name: &str) -> Project {
        Project::new(ProjectId::new(), name, SpecificationLevel::Basic, now()).unwrap()
    }

    #[test]
    fn can_create_and_find_project() {
        let repo = setup();
        let project = make_project("Agenda médica");
        repo.create(&project).unwrap();

        let found = repo.find_by_id(project.id()).unwrap();
        assert!(found.is_some());
        let found = found.unwrap();
        assert_eq!(found.name(), "Agenda médica");
        assert_eq!(found.id(), project.id());
    }

    #[test]
    fn find_by_id_returns_none_for_unknown_id() {
        let repo = setup();
        let result = repo.find_by_id(&ProjectId::new()).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn can_update_project() {
        let repo = setup();
        let mut project = make_project("Nombre original");
        repo.create(&project).unwrap();

        project.update_name("Nombre actualizado", now()).unwrap();
        project.bump_version(now());
        repo.update(&project).unwrap();

        let found = repo.find_by_id(project.id()).unwrap().unwrap();
        assert_eq!(found.name(), "Nombre actualizado");
        assert_eq!(found.version(), 2);
    }

    #[test]
    fn update_nonexistent_project_returns_error() {
        let repo = setup();
        let project = make_project("Fantasma");
        let result = repo.update(&project);
        assert!(result.is_err());
    }

    #[test]
    fn can_list_recent_projects() {
        let repo = setup();
        repo.create(&make_project("Proyecto A")).unwrap();
        repo.create(&make_project("Proyecto B")).unwrap();
        repo.create(&make_project("Proyecto C")).unwrap();

        let recent = repo.list_recent(2).unwrap();
        assert_eq!(recent.len(), 2);
    }

    #[test]
    fn list_recent_returns_empty_when_no_projects() {
        let repo = setup();
        let recent = repo.list_recent(10).unwrap();
        assert!(recent.is_empty());
    }

    #[test]
    fn can_delete_project() {
        let repo = setup();
        let project = make_project("A eliminar");
        repo.create(&project).unwrap();

        repo.delete(project.id()).unwrap();

        let found = repo.find_by_id(project.id()).unwrap();
        assert!(found.is_none());
    }

    #[test]
    fn delete_nonexistent_project_returns_error() {
        let repo = setup();
        let result = repo.delete(&ProjectId::new());
        assert!(result.is_err());
    }

    #[test]
    fn cascade_delete_removes_actors() {
        let repo = setup();
        let project = make_project("Con actores");
        repo.create(&project).unwrap();

        // Insert an actor directly to test FK cascade
        {
            let conn = repo.conn.lock().unwrap();
            conn.execute(
                "INSERT INTO actors (id, project_id, name, kind, created_at, updated_at)
                 VALUES (?1, ?2, 'Cliente', 'Person', ?3, ?4)",
                params![
                    ProjectId::new().to_string(),
                    project.id().to_string(),
                    now().to_rfc3339(),
                    now().to_rfc3339(),
                ],
            )
            .unwrap();
        }

        repo.delete(project.id()).unwrap();

        let actor_count: i64 = {
            let conn = repo.conn.lock().unwrap();
            conn.query_row(
                "SELECT COUNT(*) FROM actors WHERE project_id=?1",
                params![project.id().to_string()],
                |r| r.get(0),
            )
            .unwrap()
        };
        assert_eq!(actor_count, 0, "Actors should be deleted in cascade");
    }

    #[test]
    fn specification_level_roundtrips_through_db() {
        let repo = setup();
        let project = Project::new(
            ProjectId::new(),
            "Formal project",
            SpecificationLevel::Formal,
            now(),
        )
        .unwrap();
        repo.create(&project).unwrap();

        let found = repo.find_by_id(project.id()).unwrap().unwrap();
        assert_eq!(found.specification_level(), &SpecificationLevel::Formal);
    }
}
