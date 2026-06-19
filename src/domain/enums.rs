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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TeamRole {
    ProductOwner,
    BusinessAnalyst,
    Architect,
    BackendDeveloper,
    FrontendDeveloper,
    FullStackDeveloper,
    Tester,
    DevOps,
    SecurityAuditor,
    TechLead,
}

impl fmt::Display for TeamRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProductOwner => write!(f, "Product Owner"),
            Self::BusinessAnalyst => write!(f, "Analista de Negocio"),
            Self::Architect => write!(f, "Arquitecto"),
            Self::BackendDeveloper => write!(f, "Desarrollador Backend"),
            Self::FrontendDeveloper => write!(f, "Desarrollador Frontend"),
            Self::FullStackDeveloper => write!(f, "Desarrollador Full Stack"),
            Self::Tester => write!(f, "Tester"),
            Self::DevOps => write!(f, "DevOps"),
            Self::SecurityAuditor => write!(f, "Auditor de Seguridad"),
            Self::TechLead => write!(f, "Tech Lead"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SdlcStage {
    Requirements,
    Analysis,
    Design,
    Specification,
    TestCreation,
    Coding,
    Validation,
    Audit,
    Implementation,
}

impl fmt::Display for SdlcStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Requirements => write!(f, "Toma de requisitos"),
            Self::Analysis => write!(f, "Análisis"),
            Self::Design => write!(f, "Diseño"),
            Self::Specification => write!(f, "Especificación"),
            Self::TestCreation => write!(f, "Creación de pruebas"),
            Self::Coding => write!(f, "Codificación"),
            Self::Validation => write!(f, "Validación"),
            Self::Audit => write!(f, "Auditoría"),
            Self::Implementation => write!(f, "Implementación"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TaskPriority {
    Critical,
    High,
    #[default]
    Medium,
    Low,
}

impl fmt::Display for TaskPriority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Critical => write!(f, "Crítica"),
            Self::High => write!(f, "Alta"),
            Self::Medium => write!(f, "Media"),
            Self::Low => write!(f, "Baja"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TaskStatus {
    #[default]
    Pending,
    InProgress,
    Done,
    Blocked,
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => write!(f, "Pendiente"),
            Self::InProgress => write!(f, "En progreso"),
            Self::Done => write!(f, "Hecho"),
            Self::Blocked => write!(f, "Bloqueado"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NfCategory {
    Performance,
    Security,
    Usability,
    Reliability,
    Scalability,
    Maintainability,
}

impl fmt::Display for NfCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Performance => write!(f, "Rendimiento"),
            Self::Security => write!(f, "Seguridad"),
            Self::Usability => write!(f, "Usabilidad"),
            Self::Reliability => write!(f, "Fiabilidad"),
            Self::Scalability => write!(f, "Escalabilidad"),
            Self::Maintainability => write!(f, "Mantenibilidad"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RiskLevel {
    Low,
    #[default]
    Medium,
    High,
    Critical,
}

impl fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Low => write!(f, "Bajo"),
            Self::Medium => write!(f, "Medio"),
            Self::High => write!(f, "Alto"),
            Self::Critical => write!(f, "Crítico"),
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
