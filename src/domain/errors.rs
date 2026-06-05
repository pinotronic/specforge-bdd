use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("El nombre no puede estar vacío")]
    EmptyName,
    #[error("El título no puede estar vacío")]
    EmptyTitle,
    #[error("El código no puede estar vacío")]
    EmptyCode,
    #[error("La descripción no puede estar vacía")]
    EmptyDescription,
    #[error("El texto del paso no puede estar vacío")]
    EmptyStepText,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("El escenario requiere al menos un paso 'Dado'")]
    MissingGivenStep,
    #[error("El escenario requiere al menos un paso 'Cuando'")]
    MissingWhenStep,
    #[error("El escenario requiere al menos un paso 'Entonces'")]
    MissingThenStep,
    #[error("El título del escenario no puede estar vacío")]
    EmptyScenarioTitle,
    #[error("Sintaxis Gherkin inválida: {0}")]
    InvalidGherkinSyntax(String),
}
