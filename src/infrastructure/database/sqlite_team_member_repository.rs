use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    enums::TeamRole,
    ids::{ProjectId, TeamMemberId},
    team_member::TeamMember,
};
use crate::ports::team_member_repository::TeamMemberRepository;

pub struct SqliteTeamMemberRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteTeamMemberRepository {
    pub fn new(conn: Arc<Mutex<rusqlite::Connection>>) -> Self {
        Self { conn }
    }
}

fn role_to_db(role: &TeamRole) -> &'static str {
    match role {
        TeamRole::ProductOwner => "ProductOwner",
        TeamRole::BusinessAnalyst => "BusinessAnalyst",
        TeamRole::Architect => "Architect",
        TeamRole::BackendDeveloper => "BackendDeveloper",
        TeamRole::FrontendDeveloper => "FrontendDeveloper",
        TeamRole::FullStackDeveloper => "FullStackDeveloper",
        TeamRole::Tester => "Tester",
        TeamRole::DevOps => "DevOps",
        TeamRole::SecurityAuditor => "SecurityAuditor",
        TeamRole::TechLead => "TechLead",
    }
}

fn role_from_db(s: &str) -> Result<TeamRole> {
    match s {
        "ProductOwner" => Ok(TeamRole::ProductOwner),
        "BusinessAnalyst" => Ok(TeamRole::BusinessAnalyst),
        "Architect" => Ok(TeamRole::Architect),
        "BackendDeveloper" => Ok(TeamRole::BackendDeveloper),
        "FrontendDeveloper" => Ok(TeamRole::FrontendDeveloper),
        "FullStackDeveloper" => Ok(TeamRole::FullStackDeveloper),
        "Tester" => Ok(TeamRole::Tester),
        "DevOps" => Ok(TeamRole::DevOps),
        "SecurityAuditor" => Ok(TeamRole::SecurityAuditor),
        "TechLead" => Ok(TeamRole::TechLead),
        other => anyhow::bail!("Unknown team role: '{other}'"),
    }
}

fn parse_dt(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .with_context(|| format!("Invalid timestamp: '{s}'"))
}

impl TeamMemberRepository for SqliteTeamMemberRepository {
    fn create(&self, member: &TeamMember) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO team_members (id, project_id, name, role, email, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                member.id().to_string(),
                member.project_id().to_string(),
                member.name(),
                role_to_db(member.role()),
                member.email(),
                member.created_at().to_rfc3339(),
                member.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<TeamMember>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, name, role, email, created_at, updated_at
             FROM team_members WHERE project_id=?1 ORDER BY rowid",
        )?;
        let members: Vec<TeamMember> = stmt
            .query_map(params![project_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(|(id, pid, name, role, email, created, updated)| {
                let id: TeamMemberId = id.parse().ok()?;
                let project_id: ProjectId = pid.parse().ok()?;
                let role = role_from_db(&role).ok()?;
                let created_at = parse_dt(&created).ok()?;
                let updated_at = parse_dt(&updated).ok()?;
                TeamMember::new(id, project_id, name, role, email, created_at, updated_at).ok()
            })
            .collect();
        Ok(members)
    }

    fn delete(&self, id: &TeamMemberId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute(
            "DELETE FROM team_members WHERE id=?1",
            params![id.to_string()],
        )?;
        if rows == 0 {
            anyhow::bail!("TeamMember not found: {id}");
        }
        Ok(())
    }
}
