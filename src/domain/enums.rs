use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SpecificationLevel {
    #[default]
    Basic,
    Intermediate,
    Formal,
}

impl fmt::Display for SpecificationLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Basic => write!(f, "Básico"),
            Self::Intermediate => write!(f, "Intermedio"),
            Self::Formal => write!(f, "Formal"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ActorKind {
    #[default]
    Person,
    ExternalSystem,
    AutomatedProcess,
}

impl fmt::Display for ActorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Person => write!(f, "Persona"),
            Self::ExternalSystem => write!(f, "Sistema externo"),
            Self::AutomatedProcess => write!(f, "Proceso automático"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExampleKind {
    HappyPath,
    AlternatePath,
    InvalidData,
    BoundaryValue,
    Duplicate,
    PermissionDenied,
    StateTransition,
}

impl fmt::Display for ExampleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HappyPath => write!(f, "Camino feliz"),
            Self::AlternatePath => write!(f, "Camino alternativo"),
            Self::InvalidData => write!(f, "Datos inválidos"),
            Self::BoundaryValue => write!(f, "Valor límite"),
            Self::Duplicate => write!(f, "Duplicado"),
            Self::PermissionDenied => write!(f, "Permiso denegado"),
            Self::StateTransition => write!(f, "Transición de estado"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScenarioKind {
    Acceptance,
    Alternate,
    Error,
    Boundary,
}

impl fmt::Display for ScenarioKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Acceptance => write!(f, "Aceptación"),
            Self::Alternate => write!(f, "Alternativo"),
            Self::Error => write!(f, "Error"),
            Self::Boundary => write!(f, "Límite"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestType {
    Unit,
    Integration,
    Contract,
    Acceptance,
    Invariant,
}

impl fmt::Display for TestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unit => write!(f, "Unitaria"),
            Self::Integration => write!(f, "Integración"),
            Self::Contract => write!(f, "Contrato"),
            Self::Acceptance => write!(f, "Aceptación"),
            Self::Invariant => write!(f, "Invariante"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ValidationStatus {
    #[default]
    Draft,
    Valid,
    Warning,
    Error,
}

impl fmt::Display for ValidationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Draft => write!(f, "Borrador"),
            Self::Valid => write!(f, "Válido"),
            Self::Warning => write!(f, "Advertencia"),
            Self::Error => write!(f, "Error"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepKeyword {
    Given,
    When,
    Then,
    And,
    But,
}

impl StepKeyword {
    pub fn in_spanish(&self) -> &'static str {
        match self {
            Self::Given => "Dado",
            Self::When => "Cuando",
            Self::Then => "Entonces",
            Self::And => "Y",
            Self::But => "Pero",
        }
    }
}

impl fmt::Display for StepKeyword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.in_spanish())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WarningSeverity {
    #[default]
    Info,
    Warning,
    Error,
}

impl fmt::Display for WarningSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Info => write!(f, "Info"),
            Self::Warning => write!(f, "Advertencia"),
            Self::Error => write!(f, "Error"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SchemaKind {
    #[default]
    State,
    Operation,
}

impl fmt::Display for SchemaKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::State => write!(f, "Estado"),
            Self::Operation => write!(f, "Operación"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specification_level_default_is_basic() {
        assert_eq!(SpecificationLevel::default(), SpecificationLevel::Basic);
    }

    #[test]
    fn actor_kind_default_is_person() {
        assert_eq!(ActorKind::default(), ActorKind::Person);
    }

    #[test]
    fn validation_status_default_is_draft() {
        assert_eq!(ValidationStatus::default(), ValidationStatus::Draft);
    }

    #[test]
    fn specification_level_displays_correctly() {
        assert_eq!(SpecificationLevel::Basic.to_string(), "Básico");
        assert_eq!(SpecificationLevel::Intermediate.to_string(), "Intermedio");
        assert_eq!(SpecificationLevel::Formal.to_string(), "Formal");
    }

    #[test]
    fn actor_kind_displays_correctly() {
        assert_eq!(ActorKind::Person.to_string(), "Persona");
        assert_eq!(ActorKind::ExternalSystem.to_string(), "Sistema externo");
        assert_eq!(
            ActorKind::AutomatedProcess.to_string(),
            "Proceso automático"
        );
    }

    #[test]
    fn schema_kind_default_is_state() {
        assert_eq!(SchemaKind::default(), SchemaKind::State);
    }
}
