use axum::{
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use uuid::Uuid;
use validator::ValidationErrors;

use crate::api::dto::{ErrorResponse, ValidationError};
use crate::error::FaraidhError;

/// API error type that can be converted to HTTP response
#[derive(Debug)]
pub enum ApiError {
    /// Bad request (400)
    BadRequest(String),

    /// Validation errors (400)
    Validation(ValidationErrors),

    /// Not found (404)
    NotFound(String),

    /// Unprocessable entity (422)
    UnprocessableEntity(String),

    /// Internal server error (500)
    Internal(String),
}

impl From<FaraidhError> for ApiError {
    fn from(err: FaraidhError) -> Self {
        // Log the actual error for debugging
        tracing::error!("API Error: {:?}", err);

        match err {
            FaraidhError::NotFound { entity, id } => {
                ApiError::NotFound(format!("{} with id {} not found", entity, id))
            }
            FaraidhError::InvalidInput(msg) => ApiError::BadRequest(msg),
            FaraidhError::ConstraintViolation(msg) => ApiError::UnprocessableEntity(msg),
            FaraidhError::Calculation(msg) => ApiError::UnprocessableEntity(msg),
            FaraidhError::DatabaseConnection(err) => {
                ApiError::Internal(format!("Database error: {}", err))
            }
            FaraidhError::DatabaseTransaction(err) => {
                ApiError::Internal(format!("Database transaction error: {}", err))
            }
            FaraidhError::Internal(msg) => ApiError::Internal(format!("Internal error: {}", msg)),
        }
    }
}

impl From<ValidationErrors> for ApiError {
    fn from(err: ValidationErrors) -> Self {
        ApiError::Validation(err)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message, errors) = match self {
            ApiError::BadRequest(msg) => (
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
                msg,
                None,
            ),
            ApiError::Validation(validation_errors) => {
                let errors = convert_validation_errors(validation_errors);
                (
                    StatusCode::BAD_REQUEST,
                    "VALIDATION_ERROR",
                    "Input validation failed".to_string(),
                    Some(errors),
                )
            }
            ApiError::NotFound(msg) => (
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                msg,
                None,
            ),
            ApiError::UnprocessableEntity(msg) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "UNPROCESSABLE_ENTITY",
                msg,
                None,
            ),
            ApiError::Internal(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                msg, // Show the actual error message for debugging
                None,
            ),
        };

        let error_response = ErrorResponse {
            code: code.to_string(),
            message,
            errors,
            request_id: Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now(),
        };

        (status, Json(error_response)).into_response()
    }
}

/// Convert validator::ValidationErrors to our ValidationError format
fn convert_validation_errors(errors: ValidationErrors) -> Vec<ValidationError> {
    errors
        .field_errors()
        .into_iter()
        .flat_map(|(field, error_list)| {
            error_list.iter().map(move |error| ValidationError {
                field: field.to_string(),
                message: format!("{:?}", error.code),
            })
        })
        .collect()
}

/// Result type for API handlers
pub type ApiResult<T> = Result<T, ApiError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_not_found_error_response() {
        let error = ApiError::NotFound("Calculation with id 123 not found".to_string());
        let response = error.into_response();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn test_bad_request_error_response() {
        let error = ApiError::BadRequest("Invalid input".to_string());
        let response = error.into_response();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_internal_error_response() {
        let error = ApiError::Internal("Database connection failed".to_string());
        let response = error.into_response();

        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn test_from_faraidh_error() {
        let faraidh_error = FaraidhError::not_found("Calculation", "123");
        let api_error: ApiError = faraidh_error.into();

        match api_error {
            ApiError::NotFound(msg) => {
                assert!(msg.contains("Calculation"));
                assert!(msg.contains("123"));
            }
            _ => panic!("Expected NotFound error"),
        }
    }
}
