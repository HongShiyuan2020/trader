use axum::{Json, http::StatusCode, response::IntoResponse};
use serde_json::json;
use thiserror::Error;
use tracing::error;

use crate::util::crypto::jwt::JWTError;

#[derive(Error, Debug, Clone)]
pub enum AppError {
    #[error("Unknown error: {0}")]
    UnknownError(String),
    #[error("Unauthentication error: {0}")]
    UnauthenticationError(String),
    #[error("Unauthorization error: {0}")]
    UnauthorizationError(String),
    #[error("SQL error: {0}")]
    SQLError(String),
    #[error("SSH error: {0}")]
    SSHError(String),
    #[error("Login error: {0}")]
    LoginError(String),
}

impl From<sqlx::Error> for AppError {
    fn from(value: sqlx::Error) -> Self {
        AppError::SQLError(value.to_string())
    }
}

impl From<russh::Error> for AppError {
    fn from(value: russh::Error) -> Self {
        AppError::SSHError(value.to_string())
    }
}

impl From<JWTError> for AppError {
    fn from(value: JWTError) -> Self {
        AppError::LoginError(value.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        error!("API Error: {:?}", self);

        let (status, error_code, message) = match &self {
            AppError::UnknownError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, 50000, msg.clone()),
            AppError::UnauthenticationError(msg) => (StatusCode::UNAUTHORIZED, 40101, msg.clone()),
            AppError::UnauthorizationError(msg) => (StatusCode::UNAUTHORIZED, 40102, msg.clone()),
            AppError::SQLError(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                50001,
                "Oops! Sth. was Wrong!".to_string(),
            ),
            AppError::SSHError(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                50002,
                "Oops! Sth. was Wrong!".to_string(),
            ),
            AppError::LoginError(msg) => (StatusCode::UNAUTHORIZED, 40103, msg.clone()),
        };

        let body = Json(json!({
            "code": error_code,
            "message": message,
        }));

        (status, body).into_response()
    }
}
