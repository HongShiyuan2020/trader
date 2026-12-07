use std::sync::Arc;

use axum::extract::FromRef;

use crate::{
    error::app_error::AppError,
    model::state::ws_state::WSManager,
    util::crypto::{jwt::JWTClient, rand::rand_str},
};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub jwt_client: JWTClient,
    pub ws_manager: WSManager,
}

pub async fn get_app_state() -> Result<AppState, AppError> {
    Ok(AppState {
        jwt_client: JWTClient::new(rand_str(64).await.into_bytes()),
        ws_manager: WSManager::default(),
    })
}
