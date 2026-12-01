use axum::{extract::{FromRef, FromRequestParts}, http::{Error, StatusCode, header}};
use serde::{Deserialize, Serialize};

use crate::error::app_error::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct CurrentUser {
    pub user_id: i64,
}

impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {

        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::UnauthenticationError("Please login!".to_string()))?;
        
        let _path = parts.uri.path();
        
        Ok(CurrentUser {
            user_id: token.parse().unwrap_or(0),
        })
    }
}
