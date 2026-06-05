use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    enums::{ScenarioKind, StepKeyword, ValidationStatus},
    errors::DomainError,
    ids::{BusinessRuleId, ScenarioId, ScenarioStepId},
    scenario_step::ScenarioStep,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scenario {
    id: ScenarioId,
    rule_id: BusinessRuleId,
    code: String,
    title: String,
    language: String,
    scenario_kind: ScenarioKind,
    given_steps: Vec<ScenarioStep>,
    when_steps: Vec<ScenarioStep>,
    then_steps: Vec<ScenarioStep>,
    raw_gherkin: String,
    validation_status: ValidationStatus,
    warnings: Vec<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl Scenario {
    pub fn new(
        id: ScenarioId,
        rule_id: BusinessRuleId,
        code: impl Into<String>,
        title: impl Into<String>,
        scenario_kind: ScenarioKind,
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let code = code.into();
        let title = title.into();
        if code.trim().is_empty() {
            return Err(DomainError::EmptyCode);
        }
        if title.trim().is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        Ok(Self {
            id,
            rule_id,
            code,
            title,
            language: "es".to_owned(),
            scenario_kind,
            given_steps: Vec::new(),
            when_steps: Vec::new(),
            then_steps: Vec::new(),
            raw_gherkin: String::new(),
            validation_status: ValidationStatus::Draft,
            warnings: Vec::new(),
            created_at: now,
            updated_at: now,
        })
    }

    pub fn id(&self) -> &ScenarioId {
        &self.id
    }

    pub fn rule_id(&self) -> &BusinessRuleId {
        &self.rule_id
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn scenario_kind(&self) -> &ScenarioKind {
        &self.scenario_kind
    }

    pub fn given_steps(&self) -> &[ScenarioStep] {
        &self.given_steps
    }

    pub fn when_steps(&self) -> &[ScenarioStep] {
        &self.when_steps
    }

    pub fn then_steps(&self) -> &[ScenarioStep] {
        &self.then_steps
    }

    pub fn raw_gherkin(&self) -> &str {
        &self.raw_gherkin
    }

    pub fn validation_status(&self) -> &ValidationStatus {
        &self.validation_status
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    pub fn add_given_step(
        &mut self,
        text: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let keyword = if self.given_steps.is_empty() {
            StepKeyword::Given
        } else {
            StepKeyword::And
        };
        let order = self.given_steps.len() as u32;
        let step = ScenarioStep::new(
            ScenarioStepId::new(),
            self.id.clone(),
            order,
            keyword,
            text,
            now,
        )?;
        self.given_steps.push(step);
        self.updated_at = now;
        Ok(())
    }

    pub fn add_when_step(
        &mut self,
        text: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let keyword = if self.when_steps.is_empty() {
            StepKeyword::When
        } else {
            StepKeyword::And
        };
        let order = self.when_steps.len() as u32;
        let step = ScenarioStep::new(
            ScenarioStepId::new(),
            self.id.clone(),
            order,
            keyword,
            text,
            now,
        )?;
        self.when_steps.push(step);
        self.updated_at = now;
        Ok(())
    }

    pub fn add_then_step(
        &mut self,
        text: impl Into<String>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let keyword = if self.then_steps.is_empty() {
            StepKeyword::Then
        } else {
            StepKeyword::And
        };
        let order = self.then_steps.len() as u32;
        let step = ScenarioStep::new(
            ScenarioStepId::new(),
            self.id.clone(),
            order,
            keyword,
            text,
            now,
        )?;
        self.then_steps.push(step);
        self.updated_at = now;
        Ok(())
    }

    pub fn has_given_steps(&self) -> bool {
        !self.given_steps.is_empty()
    }

    pub fn has_when_steps(&self) -> bool {
        !self.when_steps.is_empty()
    }

    pub fn has_then_steps(&self) -> bool {
        !self.then_steps.is_empty()
    }

    pub fn set_raw_gherkin(&mut self, text: impl Into<String>, now: DateTime<Utc>) {
        self.raw_gherkin = text.into();
        self.updated_at = now;
    }

    pub fn set_validation_status(&mut self, status: ValidationStatus, now: DateTime<Utc>) {
        self.validation_status = status;
        self.updated_at = now;
    }

    pub fn add_warning(&mut self, message: impl Into<String>) {
        self.warnings.push(message.into());
    }

    pub fn clear_warnings(&mut self) {
        self.warnings.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    fn happy_path_scenario() -> Scenario {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Registro exitoso de técnico",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        s.add_given_step("que no existe ningún técnico con el correo dado", now())
            .unwrap();
        s.add_when_step("se registra un técnico con datos válidos", now())
            .unwrap();
        s.add_then_step("el técnico queda registrado en el sistema", now())
            .unwrap();
        s
    }

    #[test]
    fn scenario_rejects_empty_title() {
        let result = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "",
            ScenarioKind::Acceptance,
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyTitle);
    }

    #[test]
    fn scenario_rejects_empty_code() {
        let result = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "",
            "Título",
            ScenarioKind::Acceptance,
            now(),
        );
        assert_eq!(result.unwrap_err(), DomainError::EmptyCode);
    }

    #[test]
    fn scenario_starts_without_steps() {
        let s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Título",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        assert!(!s.has_given_steps());
        assert!(!s.has_when_steps());
        assert!(!s.has_then_steps());
    }

    #[test]
    fn scenario_add_steps_assigns_correct_keywords() {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Título",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        s.add_given_step("condición inicial", now()).unwrap();
        s.add_given_step("condición adicional", now()).unwrap();

        assert_eq!(s.given_steps()[0].keyword(), &StepKeyword::Given);
        assert_eq!(s.given_steps()[1].keyword(), &StepKeyword::And);
    }

    #[test]
    fn scenario_happy_path_has_all_step_types() {
        let s = happy_path_scenario();
        assert!(s.has_given_steps());
        assert!(s.has_when_steps());
        assert!(s.has_then_steps());
    }

    #[test]
    fn scenario_default_language_is_spanish() {
        let s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Título",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        assert_eq!(s.language(), "es");
    }

    #[test]
    fn scenario_add_step_rejects_empty_text() {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Título",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        let result = s.add_given_step("", now());
        assert_eq!(result.unwrap_err(), DomainError::EmptyStepText);
    }
}
