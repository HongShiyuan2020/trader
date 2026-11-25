use std::any::Any;

use axum::{Json, http::StatusCode, response::{IntoResponse, Response}};
use serde_json::json;

use crate::error::app_error::AppError;

pub fn handle_panic(err: Box<dyn Any + Send + 'static>) -> Response {

    if let Some(s) = err.downcast_ref::<AppError>() {
        return s.clone().into_response();
    }

    let details = if let Some(s) = err.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = err.downcast_ref::<&str>() {
        s.to_string()
    } else {
        "Unknown panic message".to_string()
    };

    tracing::error!("Request panicked: {details}");

    let body = json!({
        "code": 500,
        "message": "Internal Server Error!"
    });
    

    (StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response()
}
