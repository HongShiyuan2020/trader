use axum::Json;
use tracing::debug;

use crate::{
    error::app_error::AppError, model::{
        dto::{node::{NodeCreateQuery, NodeCreateRes}, server}, entity::{entity::Entity, node::Node, server::Server}, extension::current_user::CurrentUser,
    }, util::net::ssh::{exec_once},
};

/**
 * 创建节点：
 * 1. 创建结构体
 * 2. 登陆目标服务器
 * 3. 安装 hysteria2 （目前只需要支持这个）
 */
pub async fn create(
    user: CurrentUser,
    Json(body): Json<NodeCreateQuery>,
) -> Result<Json<NodeCreateRes>, AppError> {
    let server: Server = Server::query_by_id(&body.server_id)
        .await?
        .ok_or(AppError::UnknownError("Oops! Err!".to_string()))?;

    debug!("Server Info: {:#?}", server);

    tokio::spawn(async move {
        exec_once(
            (server.ip, server.ssh_port),
            server.ssh_user,
            server.ssh_password,
            "ls -al",
        ).await;
    });

    let mut node = Node {
        id: -1,
        name: body.node_name,
        server_id: server.id,
        node_type: body.node_type,
    };

    Node::insert(&mut node).await?;

    Ok(Json(NodeCreateRes { id: node.id }))
}

pub async fn page() {}

pub async fn health() {}
