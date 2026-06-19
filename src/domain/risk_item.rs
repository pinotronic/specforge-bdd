use chrono::{DateTime, Utc};

use crate::domain::{
    enums::{RiskLevel, SdlcStage},
    errors::DomainError,
    ids::{ProjectId, RiskItemId},
};

#[derive(Debug, Clone)]
pub struct RiskItem {
    id: RiskItemId,
    project_id: ProjectId,
    description: String,
    probability: RiskLevel,
    impact: RiskLevel,
    mitigation: String,
    stage: SdlcStage,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl RiskItem {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: RiskItemId,
        project_id: ProjectId,
        description: impl Into<String>,
        probability: RiskLevel,
        impact: RiskLevel,
        mitigation: impl Into<String>,
        stage: SdlcStage,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let description = description.into();
        if description.trim().is_empty() {
            return Err(DomainError::EmptyDescription);
        }
        Ok(Self {
            id,
            project_id,
            description,
            probability,
            impact,
            mitigation: mitigation.into(),
            stage,
            created_at,
            updated_at,
        })
    }

    pub fn id(&self) -> &RiskItemId {
        &self.id
    }

    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn probability(&self) -> &RiskLevel {
        &self.probability
    }

    pub fn impact(&self) -> &RiskLevel {
        &self.impact
    }

    pub fn mitigation(&self) -> &str {
        &self.mitigation
    }

    pub fn stage(&self) -> &SdlcStage {
        &self.stage
    }

    pub fn created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }

    pub fn updated_at(&self) -> &DateTime<Utc> {
        &self.updated_at
    }

    pub fn risk_score(&self) -> u8 {
        let prob = match &self.probability {
            RiskLevel::Low => 1u8,
            RiskLevel::Medium => 2,
            RiskLevel::High => 3,
            RiskLevel::Critical => 4,
        };
        let imp = match &self.impact {
            RiskLevel::Low => 1u8,
            RiskLevel::Medium => 2,
            RiskLevel::High => 3,
            RiskLevel::Critical => 4,
        };
        prob * imp
    }
}
