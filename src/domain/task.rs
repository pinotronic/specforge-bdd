use chrono::{DateTime, Utc};

use crate::domain::{
    enums::{SdlcStage, TaskPriority, TaskStatus},
    errors::DomainError,
    ids::{ProjectId, TaskId, TeamMemberId},
};

#[derive(Debug, Clone)]
pub struct Task {
    id: TaskId,
    project_id: ProjectId,
    assignee_id: Option<TeamMemberId>,
    stage: SdlcStage,
    priority: TaskPriority,
    title: String,
    description: String,
    status: TaskStatus,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Task {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: TaskId,
        project_id: ProjectId,
        assignee_id: Option<TeamMemberId>,
        stage: SdlcStage,
        priority: TaskPriority,
        title: impl Into<String>,
        description: impl Into<String>,
        status: TaskStatus,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        Ok(Self {
            id,
            project_id,
            assignee_id,
            stage,
            priority,
            title,
            description: description.into(),
            status,
            created_at,
            updated_at,
        })
    }

    pub fn id(&self) -> &TaskId {
        &self.id
    }

    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    pub fn assignee_id(&self) -> Option<&TeamMemberId> {
        self.assignee_id.as_ref()
    }

    pub fn stage(&self) -> &SdlcStage {
        &self.stage
    }

    pub fn priority(&self) -> &TaskPriority {
        &self.priority
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn status(&self) -> &TaskStatus {
        &self.status
    }

    pub fn created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }

    pub fn updated_at(&self) -> &DateTime<Utc> {
        &self.updated_at
    }

    pub fn set_status(&mut self, status: TaskStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }
}
