use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use crate::models::JobError;

// Convert JobError to HTTP response
impl IntoResponse for JobError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            JobError::NotFound => (StatusCode::NOT_FOUND, "Job not found"),
            JobError::InvalidStatusTransition { .. } => (StatusCode::BAD_REQUEST, "Invalid status transition"),
            JobError::InvalidPriority(_) => (StatusCode::BAD_REQUEST, "Invalid priority"),
            JobError::InvalidUuid(_) => (StatusCode::BAD_REQUEST, "Invalid UUID"),
            JobError::Validation(_) => (StatusCode::BAD_REQUEST, "Validation error"),
            JobError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
            JobError::Serialization(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Serialization error"),
        };

        let body = Json(json!({
            "error": error_message,
            "code": status.as_u16()
        }));

        (status, body).into_response()
    }
}