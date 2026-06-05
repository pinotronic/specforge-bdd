use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    enums::ValidationStatus,
    feature::{Feature, FeatureRow},
    ids::{ActorId, FeatureId, ProjectId},
};
use crate::ports::feature_repository::FeatureRepository;

pub struct SqliteFeatureRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteFeatureRepository {
    pub fn new(conn: Arc<Mutex<rusqlite::Connection>>) -> Self {
        Self { conn }
    }
}

fn status_to_db(s: &ValidationStatus) -> &'static str {
    match s {
        ValidationStatus::Draft => "Draft",
        ValidationStatus::Valid => "Valid",
        ValidationStatus::Warning => "Warning",
        ValidationStatus::Error => "Error",
    }
}

fn status_from_db(s: &str) -> Result<ValidationStatus> {
    match s {
        "Draft" => Ok(ValidationStatus::Draft),
        "Valid" => Ok(ValidationStatus::Valid),
        "Warning" => Ok(ValidationStatus::Warning),
        "Error" => Ok(ValidationStatus::Error),
        other => anyhow::bail!("Unknown validation status: '{other}'"),
    }
}

fn parse_dt(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .with_context(|| format!("Invalid timestamp: '{s}'"))
}

impl FeatureRepository for SqliteFeatureRepository {
    fn create(&self, feature: &Feature) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO features (id, project_id, code, title, description, actor_id,
             expected_result, status, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                feature.id().to_string(),
                feature.project_id().to_string(),
                feature.code(),
                feature.title(),
                feature.description(),
                feature.actor_id().map(|id| id.to_string()),
                feature.expected_result(),
                status_to_db(feature.status()),
                feature.created_at().to_rfc3339(),
                feature.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<Feature>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, code, title, description, actor_id,
                    expected_result, status, created_at, updated_at
             FROM features WHERE project_id=?1 ORDER BY rowid",
        )?;
        let features: Vec<Feature> = stmt
            .query_map(params![project_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(
                |(id, pid, code, title, desc, actor_id, exp_res, status, created, updated)| {
                    Some(Feature::from_db(FeatureRow {
                        id: id.parse().ok()?,
                        project_id: pid.parse().ok()?,
                        code,
                        title,
                        description: desc,
                        actor_id: actor_id.and_then(|s| s.parse::<ActorId>().ok()),
                        expected_result: exp_res,
                        status: status_from_db(&status).ok()?,
                        created_at: parse_dt(&created).ok()?,
                        updated_at: parse_dt(&updated).ok()?,
                    }))
                },
            )
            .collect();
        Ok(features)
    }

    fn delete(&self, id: &FeatureId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute("DELETE FROM features WHERE id=?1", params![id.to_string()])?;
        if rows == 0 {
            anyhow::bail!("Feature not found: {id}");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{enums::SpecificationLevel, ids::ProjectId, project::Project};
    use crate::infrastructure::database::{
        connection, migrations, sqlite_project_repository::SqliteProjectRepository,
    };
    use crate::ports::project_repository::ProjectRepository;
    use chrono::Utc;

    fn setup() -> (Arc<Mutex<rusqlite::Connection>>, ProjectId) {
        let conn = connection::open_in_memory().unwrap();
        migrations::run(&conn).unwrap();
        let conn = Arc::new(Mutex::new(conn));
        let project_id = ProjectId::new();
        let project = Project::new(
            project_id.clone(),
            "Test",
            SpecificationLevel::Basic,
            Utc::now(),
        )
        .unwrap();
        SqliteProjectRepository::new(conn.clone())
            .create(&project)
            .unwrap();
        (conn, project_id)
    }

    #[test]
    fn can_create_and_list_features() {
        let (conn, project_id) = setup();
        let repo = SqliteFeatureRepository::new(conn);
        let feature = Feature::new(
            FeatureId::new(),
            project_id.clone(),
            "FUN-001",
            "Registro",
            Utc::now(),
        )
        .unwrap();
        repo.create(&feature).unwrap();

        let list = repo.list_by_project(&project_id).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].code(), "FUN-001");
    }

    #[test]
    fn can_delete_feature() {
        let (conn, project_id) = setup();
        let repo = SqliteFeatureRepository::new(conn);
        let feature =
            Feature::new(FeatureId::new(), project_id.clone(), "F-1", "T", Utc::now()).unwrap();
        repo.create(&feature).unwrap();
        repo.delete(feature.id()).unwrap();
        assert!(repo.list_by_project(&project_id).unwrap().is_empty());
    }
}
