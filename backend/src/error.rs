use thiserror::Error;

/// Custom error types for the FaraidhCalc application
#[derive(Error, Debug)]
pub enum FaraidhError {
    #[error("Database connection error: {0}")]
    DatabaseConnection(#[from] sqlx::Error),

    #[error("Database transaction error: {0}")]
    DatabaseTransaction(String),

    #[error("Record not found: {entity} with id {id}")]
    NotFound { entity: String, id: String },

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Calculation error: {0}")]
    Calculation(String),

    #[error("Constraint violation: {0}")]
    ConstraintViolation(String),

    #[error("Internal server error: {0}")]
    Internal(String),
}

impl FaraidhError {
    pub fn not_found(entity: &str, id: &str) -> Self {
        Self::NotFound {
            entity: entity.to_string(),
            id: id.to_string(),
        }
    }

    pub fn invalid_input(msg: &str) -> Self {
        Self::InvalidInput(msg.to_string())
    }

    pub fn calculation(msg: &str) -> Self {
        Self::Calculation(msg.to_string())
    }

    pub fn constraint(msg: &str) -> Self {
        Self::ConstraintViolation(msg.to_string())
    }

    pub fn internal(msg: &str) -> Self {
        Self::Internal(msg.to_string())
    }
}

pub type Result<T> = std::result::Result<T, FaraidhError>;
