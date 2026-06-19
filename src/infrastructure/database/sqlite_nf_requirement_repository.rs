use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    enums::{NfCategory, TaskPriority},
    ids::{NfRequirementId, ProjectId},
    nf_requirement::NfRequirement,
};
use crate::ports::nf_requirement_repository::NfRequirementRepository;

pub struct SqliteNfRequirementRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteNfRequirementRepository {
    pub fn new(conn: Arc<Mutex<rusqlite::Connection>>) -> Self {
        Self { conn }
    }
}

fn category_to_db(c: &NfCategory) -> &'static str {
    match c {
        NfCategory::Performance => "Performance",
        NfCategory::Security => "Security",
        NfCategory::Usability => "Usability",
        NfCategory::Reliability => "Reliability",
        NfCategory::Scalability => "Scalability",
        NfCategory::Maintainability => "Maintainability",
    }
}

fn category_from_db(s: &str) -> Result<NfCategory> {
    match s {
        "Performance" => Ok(NfCategory::Performance),
        "Security" => Ok(NfCategory::Security),
        "Usability" => Ok(NfCategory::Usability),
        "Reliability" => Ok(NfCategory::Reliability),
        "Scalability" => Ok(NfCategory::Scalability),
        "Maintainability" => Ok(NfCategory::Maintainability),
        other => anyhow::bail!("Unknown NF category: '{other}'"),
    }
}

fn priority_to_db(p: &TaskPriority) -> &'static str {
    match p {
        TaskPriority::Critical => "Critical",
        TaskPriority::High => "High",
        TaskPriority::Medium => "Medium",
        TaskPriority::Low => "Low",
    }
}

fn priority_from_db(s: &str) -> Result<TaskPriority> {
    match s {
        "Critical" => Ok(TaskPriority::Critical),
        "High" => Ok(TaskPriority::High),
        "Medium" => Ok(TaskPriority::Medium),
        "Low" => Ok(TaskPriority::Low),
        other => anyhow::bail!("Unknown task priority: '{other}'"),
    }
}

fn parse_dt(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .with_context(|| format!("Invalid timestamp: '{s}'"))
}

impl NfRequirementRepository for SqliteNfRequirementRepository {
    fn create(&self, req: &NfRequirement) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO nf_requirements (id, project_id, category, description, acceptance_criteria, priority, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                req.id().to_string(),
                req.project_id().to_string(),
                category_to_db(req.category()),
                req.description(),
                req.acceptance_criteria(),
                priority_to_db(req.priority()),
                req.created_at().to_rfc3339(),
                req.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<NfRequirement>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, category, description, acceptance_criteria, priority, created_at, updated_at
             FROM nf_requirements WHERE project_id=?1 ORDER BY rowid",
        )?;
        let reqs: Vec<NfRequirement> = stmt
            .query_map(params![project_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(
                |(id, pid, category, desc, criteria, priority, created, updated)| {
                    let id: NfRequirementId = id.parse().ok()?;
                    let project_id: ProjectId = pid.parse().ok()?;
                    let category = category_from_db(&category).ok()?;
                    let priority = priority_from_db(&priority).ok()?;
                    let created_at = parse_dt(&created).ok()?;
                    let updated_at = parse_dt(&updated).ok()?;
                    NfRequirement::new(
                        id, project_id, category, desc, criteria, priority, created_at, updated_at,
                    )
                    .ok()
                },
            )
            .collect();
        Ok(reqs)
    }

    fn delete(&self, id: &NfRequirementId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute(
            "DELETE FROM nf_requirements WHERE id=?1",
            params![id.to_string()],
        )?;
        if rows == 0 {
            anyhow::bail!("NfRequirement not found: {id}");
        }
        Ok(())
    }
}
