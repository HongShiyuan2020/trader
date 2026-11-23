use axum::{Json, http::StatusCode, response::IntoResponse};
use serde_json::json;
use thiserror::Error;
use tracing::error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Unknown error: {0}")]
    UnknownError(String),
    #[error("Unauthentication error: {0}")]
    UnauthenticationError(String),
    #[error("Unauthorization error: {0}")]
    UnauthorizationError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        error!("API Error: {:?}", self);

        let (status, error_code, message) = match &self {
            AppError::UnknownError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, 50000, msg.clone()),
            AppError::UnauthenticationError(msg) => (StatusCode::UNAUTHORIZED, 40101, msg.clone()),
            AppError::UnauthorizationError(msg) => (StatusCode::UNAUTHORIZED, 40102, msg.clone()),
        };

        let body = Json(json!({
            "code": error_code,
            "message": message,
        }));

        (status, body).into_response()
    }
}
