use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    enums::{RiskLevel, SdlcStage},
    ids::{ProjectId, RiskItemId},
    risk_item::RiskItem,
};
use crate::ports::risk_item_repository::RiskItemRepository;

pub struct SqliteRiskItemRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteRiskItemRepository {
    pub fn new(conn: Arc<Mutex<rusqlite::Connection>>) -> Self {
        Self { conn }
    }
}

fn level_to_db(l: &RiskLevel) -> &'static str {
    match l {
        RiskLevel::Low => "Low",
        RiskLevel::Medium => "Medium",
        RiskLevel::High => "High",
        RiskLevel::Critical => "Critical",
    }
}

fn level_from_db(s: &str) -> Result<RiskLevel> {
    match s {
        "Low" => Ok(RiskLevel::Low),
        "Medium" => Ok(RiskLevel::Medium),
        "High" => Ok(RiskLevel::High),
        "Critical" => Ok(RiskLevel::Critical),
        other => anyhow::bail!("Unknown risk level: '{other}'"),
    }
}

fn stage_to_db(stage: &SdlcStage) -> &'static str {
    match stage {
        SdlcStage::Requirements => "Requirements",
        SdlcStage::Analysis => "Analysis",
        SdlcStage::Design => "Design",
        SdlcStage::Specification => "Specification",
        SdlcStage::TestCreation => "TestCreation",
        SdlcStage::Coding => "Coding",
        SdlcStage::Validation => "Validation",
        SdlcStage::Audit => "Audit",
        SdlcStage::Implementation => "Implementation",
    }
}

fn stage_from_db(s: &str) -> Result<SdlcStage> {
    match s {
        "Requirements" => Ok(SdlcStage::Requirements),
        "Analysis" => Ok(SdlcStage::Analysis),
        "Design" => Ok(SdlcStage::Design),
        "Specification" => Ok(SdlcStage::Specification),
        "TestCreation" => Ok(SdlcStage::TestCreation),
        "Coding" => Ok(SdlcStage::Coding),
        "Validation" => Ok(SdlcStage::Validation),
        "Audit" => Ok(SdlcStage::Audit),
        "Implementation" => Ok(SdlcStage::Implementation),
        other => anyhow::bail!("Unknown SDLC stage: '{other}'"),
    }
}

fn parse_dt(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .with_context(|| format!("Invalid timestamp: '{s}'"))
}

impl RiskItemRepository for SqliteRiskItemRepository {
    fn create(&self, item: &RiskItem) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO risk_items (id, project_id, description, probability, impact, mitigation, stage, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                item.id().to_string(),
                item.project_id().to_string(),
                item.description(),
                level_to_db(item.probability()),
                level_to_db(item.impact()),
                item.mitigation(),
                stage_to_db(item.stage()),
                item.created_at().to_rfc3339(),
                item.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<RiskItem>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, description, probability, impact, mitigation, stage, created_at, updated_at
             FROM risk_items WHERE project_id=?1 ORDER BY rowid",
        )?;
        let items: Vec<RiskItem> = stmt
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
                    row.get::<_, String>(8)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(
                |(id, pid, desc, prob, impact, mitigation, stage, created, updated)| {
                    let id: RiskItemId = id.parse().ok()?;
                    let project_id: ProjectId = pid.parse().ok()?;
                    let probability = level_from_db(&prob).ok()?;
                    let impact = level_from_db(&impact).ok()?;
                    let stage = stage_from_db(&stage).ok()?;
                    let created_at = parse_dt(&created).ok()?;
                    let updated_at = parse_dt(&updated).ok()?;
                    RiskItem::new(
                        id,
                        project_id,
                        desc,
                        probability,
                        impact,
                        mitigation,
                        stage,
                        created_at,
                        updated_at,
                    )
                    .ok()
                },
            )
            .collect();
        Ok(items)
    }

    fn delete(&self, id: &RiskItemId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute(
            "DELETE FROM risk_items WHERE id=?1",
            params![id.to_string()],
        )?;
        if rows == 0 {
            anyhow::bail!("RiskItem not found: {id}");
        }
        Ok(())
    }
}
