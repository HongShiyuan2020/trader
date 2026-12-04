use std::sync::Arc;

use axum::{
    extract::{FromRef, FromRequestParts},
    http::{Error, StatusCode, header},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::{error::app_error::AppError, util::crypto::jwt::JWTClient};

#[derive(Debug, Serialize, Deserialize)]
pub struct CurrentUser {
    pub user_id: i64,
    pub signed_at: i64,
    pub session_id: String,
    pub expeired_at: i64,
}

fn default_session_id() -> Option<String> {
    None
}

impl<S> FromRequestParts<S> for CurrentUser
where
    Arc<JWTClient>: FromRef<S>,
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
        let jwt_client = Arc::<JWTClient>::from_ref(state);

        let cur_user: CurrentUser = jwt_client.decode(token.to_string()).await?;
        if cur_user.expeired_at < Utc::now().timestamp() {
            return Err(AppError::UnauthorizationError("Token Expeired!".to_string()));
        }

        info!("{:#?} visited {}", cur_user, _path);

        Ok(cur_user)
    }
}

