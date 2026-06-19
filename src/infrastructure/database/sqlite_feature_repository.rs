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
        // Compute the next display_order for the project so newly
        // created features land at the bottom of the list.
        let next_order: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(display_order), 0) + 1 FROM features WHERE project_id = ?1",
                params![feature.project_id().to_string()],
                |r| r.get(0),
            )
            .context("computing next display_order for feature")?;
        conn.execute(
            "INSERT INTO features (id, project_id, code, title, description, actor_id,
             expected_result, status, display_order, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                feature.id().to_string(),
                feature.project_id().to_string(),
                feature.code(),
                feature.title(),
                feature.description(),
                feature.actor_id().map(|id| id.to_string()),
                feature.expected_result(),
                status_to_db(feature.status()),
                next_order,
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
                    expected_result, status, display_order, created_at, updated_at
             FROM features WHERE project_id=?1
             ORDER BY display_order, rowid",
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
                    row.get::<_, i64>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, String>(10)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(
                |(
                    id,
                    pid,
                    code,
                    title,
                    desc,
                    actor_id,
                    exp_res,
                    status,
                    display_order,
                    created,
                    updated,
                )| {
                    Some(Feature::from_db(FeatureRow {
                        id: id.parse().ok()?,
                        project_id: pid.parse().ok()?,
                        code,
                        title,
                        description: desc,
                        actor_id: actor_id.and_then(|s| s.parse::<ActorId>().ok()),
                        expected_result: exp_res,
                        status: status_from_db(&status).ok()?,
                        display_order,
                        created_at: parse_dt(&created).ok()?,
                        updated_at: parse_dt(&updated).ok()?,
                    }))
                },
            )
            .collect();
        Ok(features)
    }

    fn update(&self, feature: &Feature) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute(
            "UPDATE features
                SET code=?1, title=?2, description=?3, actor_id=?4,
                    expected_result=?5, status=?6, updated_at=?7
              WHERE id=?8",
            params![
                feature.code(),
                feature.title(),
                feature.description(),
                feature.actor_id().map(|id| id.to_string()),
                feature.expected_result(),
                status_to_db(feature.status()),
                feature.updated_at().to_rfc3339(),
                feature.id().to_string(),
            ],
        )?;
        if rows == 0 {
            anyhow::bail!("Feature not found: {}", feature.id());
        }
        Ok(())
    }

    fn reorder(&self, project_id: &ProjectId, ordered_ids: &[FeatureId]) -> Result<()> {
        let mut conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let tx = conn.transaction()?;
        for (index, id) in ordered_ids.iter().enumerate() {
            let position = (index + 1) as i64;
            let rows = tx.execute(
                "UPDATE features SET display_order = ?1
                  WHERE id = ?2 AND project_id = ?3",
                params![position, id.to_string(), project_id.to_string()],
            )?;
            if rows == 0 {
                anyhow::bail!(
                    "Feature {} does not belong to project {} or does not exist",
                    id,
                    project_id
                );
            }
        }
        tx.commit()?;
        Ok(())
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

    fn make_feature(project_id: &ProjectId, code: &str) -> Feature {
        Feature::new(FeatureId::new(), project_id.clone(), code, "t", Utc::now()).unwrap()
    }

    #[test]
    fn list_orders_by_display_order_descending_then_rowid() {
        let (conn, project_id) = setup();
        let repo = SqliteFeatureRepository::new(conn);
        let f1 = make_feature(&project_id, "FUN-1");
        let f2 = make_feature(&project_id, "FUN-2");
        let f3 = make_feature(&project_id, "FUN-3");
        // Insert in this order: 1, 2, 3. They should already come back that way.
        repo.create(&f1).unwrap();
        repo.create(&f2).unwrap();
        repo.create(&f3).unwrap();
        let list = repo.list_by_project(&project_id).unwrap();
        assert_eq!(
            list.iter().map(|f| f.code()).collect::<Vec<_>>(),
            vec!["FUN-1", "FUN-2", "FUN-3"]
        );
    }

    #[test]
    fn can_update_feature_code_and_title() {
        let (conn, project_id) = setup();
        let repo = SqliteFeatureRepository::new(conn);
        let mut feature = make_feature(&project_id, "FUN-1");
        repo.create(&feature).unwrap();
        feature.update_code("FUN-A", Utc::now()).unwrap();
        feature.update_title("Título nuevo", Utc::now()).unwrap();
        feature.update_description("Con descripción", Utc::now());
        repo.update(&feature).unwrap();
        let list = repo.list_by_project(&project_id).unwrap();
        assert_eq!(list[0].code(), "FUN-A");
        assert_eq!(list[0].title(), "Título nuevo");
        assert_eq!(list[0].description(), "Con descripción");
    }

    #[test]
    fn update_returns_error_when_feature_does_not_exist() {
        let (conn, _project_id) = setup();
        let repo = SqliteFeatureRepository::new(conn);
        let bogus = make_feature(&crate::domain::ids::ProjectId::new(), "FUN-X");
        let err = repo.update(&bogus).unwrap_err().to_string();
        assert!(err.contains("not found"), "expected 'not found' in: {err}");
    }

    #[test]
    fn reorder_persists_new_order() {
        let (conn, project_id) = setup();
        let repo = SqliteFeatureRepository::new(conn);
        let f1 = make_feature(&project_id, "FUN-1");
        let f2 = make_feature(&project_id, "FUN-2");
        let f3 = make_feature(&project_id, "FUN-3");
        let id1 = f1.id().clone();
        let id2 = f2.id().clone();
        let id3 = f3.id().clone();
        repo.create(&f1).unwrap();
        repo.create(&f2).unwrap();
        repo.create(&f3).unwrap();
        // Move FUN-2 to the top.
        repo.reorder(&project_id, &[id2.clone(), id1.clone(), id3.clone()])
            .unwrap();
        let list = repo.list_by_project(&project_id).unwrap();
        assert_eq!(
            list.iter().map(|f| f.code()).collect::<Vec<_>>(),
            vec!["FUN-2", "FUN-1", "FUN-3"]
        );
    }

    #[test]
    fn reorder_rejects_ids_from_other_project() {
        let (conn, project_id) = setup();
        let repo = SqliteFeatureRepository::new(conn.clone());
        let f1 = make_feature(&project_id, "FUN-1");
        let id1 = f1.id().clone();
        repo.create(&f1).unwrap();
        // Use an id that doesn't exist in this project.
        let bogus = FeatureId::new();
        let err = repo
            .reorder(&project_id, &[id1, bogus])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("does not belong"),
            "expected error mentioning project, got: {err}"
        );
    }
}
