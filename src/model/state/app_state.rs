use std::{fmt::Debug, sync::Arc};

use axum::extract::FromRef;

use crate::{error::app_error::AppError, model::state::ws_state::WSManager, util::crypto::jwt::JWTClient};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub jwt_client: Arc<JWTClient>,
    pub ws_manager: WSManager,
}

pub async fn get_app_state() -> Result<AppState, AppError> {
    Ok(AppState {
        jwt_client: Arc::new(JWTClient::new(b"1234567890".to_vec())),
        ws_manager: WSManager::default(),
    })
}
