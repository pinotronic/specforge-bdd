use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    business_rule::{BusinessRule, BusinessRuleRow},
    enums::ValidationStatus,
    ids::{BusinessRuleId, FeatureId},
};
use crate::ports::business_rule_repository::BusinessRuleRepository;

pub struct SqliteBusinessRuleRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteBusinessRuleRepository {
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

impl BusinessRuleRepository for SqliteBusinessRuleRepository {
    fn create(&self, rule: &BusinessRule) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO business_rules (id, feature_id, code, title, description,
             formal_required, status, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                rule.id().to_string(),
                rule.feature_id().to_string(),
                rule.code(),
                rule.title(),
                rule.description(),
                rule.is_formal_required() as i64,
                status_to_db(rule.status()),
                rule.created_at().to_rfc3339(),
                rule.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn list_by_feature(&self, feature_id: &FeatureId) -> Result<Vec<BusinessRule>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, feature_id, code, title, description,
                    formal_required, status, created_at, updated_at
             FROM business_rules WHERE feature_id=?1 ORDER BY rowid",
        )?;
        let rules: Vec<BusinessRule> = stmt
            .query_map(params![feature_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(
                |(id, fid, code, title, desc, formal, status, created, updated)| {
                    Some(BusinessRule::from_db(BusinessRuleRow {
                        id: id.parse().ok()?,
                        feature_id: fid.parse().ok()?,
                        code,
                        title,
                        description: desc,
                        formal_required: formal != 0,
                        status: status_from_db(&status).ok()?,
                        created_at: parse_dt(&created).ok()?,
                        updated_at: parse_dt(&updated).ok()?,
                    }))
                },
            )
            .collect();
        Ok(rules)
    }

    fn delete(&self, id: &BusinessRuleId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute(
            "DELETE FROM business_rules WHERE id=?1",
            params![id.to_string()],
        )?;
        if rows == 0 {
            anyhow::bail!("BusinessRule not found: {id}");
        }
        Ok(())
    }

    fn set_formal(&self, id: &BusinessRuleId, formal: bool) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "UPDATE business_rules SET formal_required=?1 WHERE id=?2",
            params![formal as i64, id.to_string()],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        enums::SpecificationLevel,
        feature::Feature,
        ids::{FeatureId, ProjectId},
        project::Project,
    };
    use crate::infrastructure::database::{
        connection, migrations, sqlite_feature_repository::SqliteFeatureRepository,
        sqlite_project_repository::SqliteProjectRepository,
    };
    use crate::ports::{
        feature_repository::FeatureRepository, project_repository::ProjectRepository,
    };
    use chrono::Utc;

    fn setup() -> (Arc<Mutex<rusqlite::Connection>>, FeatureId) {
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
        let feature_id = FeatureId::new();
        let feature = Feature::new(
            feature_id.clone(),
            project_id.clone(),
            "F-1",
            "F",
            Utc::now(),
        )
        .unwrap();
        SqliteFeatureRepository::new(conn.clone())
            .create(&feature)
            .unwrap();
        (conn, feature_id)
    }

    #[test]
    fn can_create_and_list_rules() {
        let (conn, feature_id) = setup();
        let repo = SqliteBusinessRuleRepository::new(conn);
        let rule = BusinessRule::new(
            BusinessRuleId::new(),
            feature_id.clone(),
            "RN-001",
            "Regla de prueba",
            "El correo debe ser único",
            Utc::now(),
        )
        .unwrap();
        repo.create(&rule).unwrap();

        let list = repo.list_by_feature(&feature_id).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].code(), "RN-001");
    }

    #[test]
    fn can_delete_rule() {
        let (conn, feature_id) = setup();
        let repo = SqliteBusinessRuleRepository::new(conn);
        let rule = BusinessRule::new(
            BusinessRuleId::new(),
            feature_id.clone(),
            "R-1",
            "T",
            "D",
            Utc::now(),
        )
        .unwrap();
        repo.create(&rule).unwrap();
        repo.delete(rule.id()).unwrap();
        assert!(repo.list_by_feature(&feature_id).unwrap().is_empty());
    }

    #[test]
    fn formal_required_flag_roundtrips() {
        let (conn, feature_id) = setup();
        let repo = SqliteBusinessRuleRepository::new(conn);
        let mut rule = BusinessRule::new(
            BusinessRuleId::new(),
            feature_id.clone(),
            "R-1",
            "T",
            "D",
            Utc::now(),
        )
        .unwrap();
        rule.mark_as_formal(Utc::now());
        repo.create(&rule).unwrap();
        let found = repo.list_by_feature(&feature_id).unwrap();
        assert!(found[0].is_formal_required());
    }

    #[test]
    fn can_toggle_formal_flag() {
        let (conn, feature_id) = setup();
        let repo = SqliteBusinessRuleRepository::new(conn);
        let rule = BusinessRule::new(
            BusinessRuleId::new(),
            feature_id.clone(),
            "R-2",
            "Título",
            "Descripción",
            Utc::now(),
        )
        .unwrap();
        repo.create(&rule).unwrap();

        // Initially false
        let found = repo.list_by_feature(&feature_id).unwrap();
        assert!(!found[0].is_formal_required());

        // Set to true
        repo.set_formal(rule.id(), true).unwrap();
        let found = repo.list_by_feature(&feature_id).unwrap();
        assert!(found[0].is_formal_required());

        // Set back to false
        repo.set_formal(rule.id(), false).unwrap();
        let found = repo.list_by_feature(&feature_id).unwrap();
        assert!(!found[0].is_formal_required());
    }
}
