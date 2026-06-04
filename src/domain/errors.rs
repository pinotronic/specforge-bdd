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
}
