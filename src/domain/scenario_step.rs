use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    enums::StepKeyword,
    errors::DomainError,
    ids::{ScenarioId, ScenarioStepId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioStep {
    id: ScenarioStepId,
    scenario_id: ScenarioId,
    step_order: u32,
    keyword: StepKeyword,
    text: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl ScenarioStep {
    pub fn new(
        id: ScenarioStepId,
        scenario_id: ScenarioId,
        step_order: u32,
        keyword: StepKeyword,
        text: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let text = text.into();
        if text.trim().is_empty() {
            return Err(DomainError::EmptyStepText);
        }
        Ok(Self {
            id,
            scenario_id,
            step_order,
            keyword,
            text,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn id(&self) -> &ScenarioStepId {
        &self.id
    }

    pub fn scenario_id(&self) -> &ScenarioId {
        &self.scenario_id
    }

    pub fn step_order(&self) -> u32 {
        self.step_order
    }

    pub fn keyword(&self) -> &StepKeyword {
        &self.keyword
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    #[test]
    fn step_rejects_empty_text() {
        let result = ScenarioStep::new(
            ScenarioStepId::new(),
            ScenarioId::new(),
            0,
            StepKeyword::Given,
            "",
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyStepText);
    }

    #[test]
    fn step_creation_succeeds_with_valid_text() {
        let step = ScenarioStep::new(
            ScenarioStepId::new(),
            ScenarioId::new(),
            0,
            StepKeyword::Given,
            "existe una cita activa",
            now(),
        )
        .unwrap();
        assert_eq!(step.text(), "existe una cita activa");
        assert_eq!(step.keyword(), &StepKeyword::Given);
        assert_eq!(step.step_order(), 0);
    }

    #[test]
    fn step_keyword_renders_in_spanish() {
        assert_eq!(StepKeyword::Given.in_spanish(), "Dado");
        assert_eq!(StepKeyword::When.in_spanish(), "Cuando");
        assert_eq!(StepKeyword::Then.in_spanish(), "Entonces");
        assert_eq!(StepKeyword::And.in_spanish(), "Y");
        assert_eq!(StepKeyword::But.in_spanish(), "Pero");
    }
}
