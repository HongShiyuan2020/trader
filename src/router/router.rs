use axum::{
    Router,
    routing::{get, post},
};
use tower_http::catch_panic::CatchPanicLayer;

use crate::{
    error::global::handle_panic,
    handler::{
        node_handler, plan_handler, script_handler, server_handler, ssh_key_handler, user_handler,
        ws::ws,
    },
    model::state::app_state::get_app_state,
};

pub async fn router() -> Router {
    Router::new()
        .route("/health", get(|| async { "Health OK!" }))
        .route("/health", post(|| async { "Health OK! \n Answer Post!" }))
        .route("/api/server/create", post(server_handler::create))
        .route("/api/server/page", get(server_handler::page))
        .route(
            "/api/server/health/{server_id}",
            get(server_handler::health_check),
        )
        .route("/api/node/page", get(node_handler::page))
        .route("/api/node/create", post(node_handler::create))
        .route("/api/plan/page", get(plan_handler::page))
        .route("/api/plan/create", post(plan_handler::create))
        .route("/api/plan/subscribe", post(plan_handler::subscribe))
        .route("/api/plan/user/page", get(plan_handler::get_plan_by_user))
        .route("/api/plan/node/page", get(plan_handler::get_node_by_plan))
        .route("/api/user/page", get(user_handler::page))
        .route("/api/user/create", post(user_handler::create))
        .route("/api/login", post(user_handler::login))
        .route("/api/ssh/key/create", post(ssh_key_handler::create))
        .route("/api/ssh/key/page", get(ssh_key_handler::page))
        .route("/api/script/create", post(script_handler::create))
        .route("/api/script/page", get(script_handler::page))
        .route("/api/script/update", post(script_handler::update))
        .route("/ws", get(ws::ws_handler))
        .layer(CatchPanicLayer::custom(handle_panic))
        .with_state(get_app_state().await.unwrap())
}
