use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    enums::{SdlcStage, TaskPriority, TaskStatus},
    ids::{ProjectId, TaskId, TeamMemberId},
    task::Task,
};
use crate::ports::task_repository::TaskRepository;

pub struct SqliteTaskRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteTaskRepository {
    pub fn new(conn: Arc<Mutex<rusqlite::Connection>>) -> Self {
        Self { conn }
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

fn status_to_db(s: &TaskStatus) -> &'static str {
    match s {
        TaskStatus::Pending => "Pending",
        TaskStatus::InProgress => "InProgress",
        TaskStatus::Done => "Done",
        TaskStatus::Blocked => "Blocked",
    }
}

fn status_from_db(s: &str) -> Result<TaskStatus> {
    match s {
        "Pending" => Ok(TaskStatus::Pending),
        "InProgress" => Ok(TaskStatus::InProgress),
        "Done" => Ok(TaskStatus::Done),
        "Blocked" => Ok(TaskStatus::Blocked),
        other => anyhow::bail!("Unknown task status: '{other}'"),
    }
}

fn parse_dt(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .with_context(|| format!("Invalid timestamp: '{s}'"))
}

impl TaskRepository for SqliteTaskRepository {
    fn create(&self, task: &Task) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO tasks (id, project_id, assignee_id, stage, priority, title, description, status, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                task.id().to_string(),
                task.project_id().to_string(),
                task.assignee_id().map(|id| id.to_string()),
                stage_to_db(task.stage()),
                priority_to_db(task.priority()),
                task.title(),
                task.description(),
                status_to_db(task.status()),
                task.created_at().to_rfc3339(),
                task.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<Task>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, assignee_id, stage, priority, title, description, status, created_at, updated_at
             FROM tasks WHERE project_id=?1 ORDER BY rowid",
        )?;
        let tasks: Vec<Task> = stmt
            .query_map(params![project_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(
                |(id, pid, assignee, stage, priority, title, desc, status, created, updated)| {
                    let id: TaskId = id.parse().ok()?;
                    let project_id: ProjectId = pid.parse().ok()?;
                    let assignee_id: Option<TeamMemberId> = assignee.and_then(|s| s.parse().ok());
                    let stage = stage_from_db(&stage).ok()?;
                    let priority = priority_from_db(&priority).ok()?;
                    let status = status_from_db(&status).ok()?;
                    let created_at = parse_dt(&created).ok()?;
                    let updated_at = parse_dt(&updated).ok()?;
                    Task::new(
                        id,
                        project_id,
                        assignee_id,
                        stage,
                        priority,
                        title,
                        desc,
                        status,
                        created_at,
                        updated_at,
                    )
                    .ok()
                },
            )
            .collect();
        Ok(tasks)
    }

    fn update_status(&self, id: &TaskId, status: &TaskStatus) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "UPDATE tasks SET status=?1, updated_at=?2 WHERE id=?3",
            params![
                status_to_db(status),
                Utc::now().to_rfc3339(),
                id.to_string(),
            ],
        )?;
        Ok(())
    }

    fn delete(&self, id: &TaskId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute("DELETE FROM tasks WHERE id=?1", params![id.to_string()])?;
        if rows == 0 {
            anyhow::bail!("Task not found: {id}");
        }
        Ok(())
    }
}
