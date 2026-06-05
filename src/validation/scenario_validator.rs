use crate::domain::{errors::ValidationError, scenario::Scenario};

pub struct ScenarioValidator;

impl ScenarioValidator {
    pub fn validate(scenario: &Scenario) -> Result<(), ValidationError> {
        if scenario.title().trim().is_empty() {
            return Err(ValidationError::EmptyScenarioTitle);
        }
        if !scenario.has_given_steps() {
            return Err(ValidationError::MissingGivenStep);
        }
        if !scenario.has_when_steps() {
            return Err(ValidationError::MissingWhenStep);
        }
        if !scenario.has_then_steps() {
            return Err(ValidationError::MissingThenStep);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        enums::ScenarioKind,
        ids::{BusinessRuleId, ScenarioId},
        scenario::Scenario,
    };
    use chrono::Utc;

    fn now() -> chrono::DateTime<Utc> {
        Utc::now()
    }

    fn complete_scenario() -> Scenario {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Registrar técnico",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        s.add_given_step("que el técnico no existe", now()).unwrap();
        s.add_when_step("se registra con datos válidos", now())
            .unwrap();
        s.add_then_step("el técnico queda registrado", now())
            .unwrap();
        s
    }

    #[test]
    fn complete_scenario_passes_validation() {
        let s = complete_scenario();
        assert!(ScenarioValidator::validate(&s).is_ok());
    }

    #[test]
    fn scenario_without_given_step_fails() {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Título",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        s.add_when_step("acción", now()).unwrap();
        s.add_then_step("resultado", now()).unwrap();

        let result = ScenarioValidator::validate(&s);
        assert_eq!(result.unwrap_err(), ValidationError::MissingGivenStep);
    }

    #[test]
    fn scenario_without_when_step_fails() {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Título",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        s.add_given_step("contexto", now()).unwrap();
        s.add_then_step("resultado", now()).unwrap();

        let result = ScenarioValidator::validate(&s);
        assert_eq!(result.unwrap_err(), ValidationError::MissingWhenStep);
    }

    #[test]
    fn scenario_without_then_step_fails() {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Título",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        s.add_given_step("contexto", now()).unwrap();
        s.add_when_step("acción", now()).unwrap();

        let result = ScenarioValidator::validate(&s);
        assert_eq!(result.unwrap_err(), ValidationError::MissingThenStep);
    }

    #[test]
    fn error_scenario_also_requires_all_steps() {
        let s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Rechazar duplicado",
            ScenarioKind::Error,
            now(),
        )
        .unwrap();

        let result = ScenarioValidator::validate(&s);
        assert_eq!(result.unwrap_err(), ValidationError::MissingGivenStep);
    }
}
