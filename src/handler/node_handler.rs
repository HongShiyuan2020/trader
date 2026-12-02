use axum::{
    Json,
    extract::{Path, Query},
};
use tracing::debug;

use crate::{
    error::app_error::AppError, model::{
        dto::{
            node::{NodeCreateQuery, NodeCreateRes, NodeHealthRes, NodePageQuery},
            page::Page,
        }, entity::{
            entity::Entity, node::{Node, NodeStatus}, server::Server, ssh_key::SSHKey,
        }, extension::current_user::CurrentUser,
    }, util::net::ssh::{exec_once, exec_once_with_key},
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
    // 1. Get the server info for deploing.
    let server: Server = Server::query_by_id(&body.server_id)
        .await?
        .ok_or(AppError::UnknownError("Oops! Err!".to_string()))?;

    debug!("Server Info: {:#?}", server);

    // 2. Create Node record in table.
    let mut node = Node {
        id: -1,
        name: body.node_name,
        server_id: body.server_id,
        node_type: body.node_type,
        status: NodeStatus::Inited,
    };
    Node::insert(&mut node).await?;

    let key = SSHKey::query_by_id(&1).await?.ok_or(AppError::UnknownError("".to_string()))?;

    // 3. Run deploied script by ssh. (async)
    tokio::spawn(async move {   
        if let Ok(()) = exec_once_with_key(
            (server.ip, server.ssh_port),
            server.ssh_user.as_str(),
            key.get_pri_key(), 
            "ls -al",
        )
        .await {
            Node::update_status(&node.id, &NodeStatus::Created).await.unwrap(); 
        } else {
            Node::update_status(&node.id, &NodeStatus::FailedCreated).await.unwrap();
        }
    });

    // 4. Return the id of node.
    Ok(Json(NodeCreateRes { id: node.id }))
}

pub async fn page(
    user: CurrentUser,
    Query(params): Query<NodePageQuery>,
) -> Result<Json<Page<Node>>, AppError> {
    Ok(Json(Page {
        data: Node::page(params.page, params.size, Node::id_name(), "DESC").await?,
        total: Node::count().await?,
        page: params.page,
        page_size: params.size,
    }))
}

pub async fn health(
    user: CurrentUser,
    Path(node_id): Path<i64>,
) -> Result<Json<NodeHealthRes>, AppError> {
    let mut node = Node::query_by_id(&node_id)
        .await?
        .ok_or(AppError::UnknownError("Node Not Found".to_string()))?;

    if node.node_type.eq("hysteria2") {
    } else {
        return Err(AppError::UnknownError("Unsupprted Node Type".to_string()));
    }

    Ok(Json(NodeHealthRes {
        id: todo!(),
        is_health: todo!(),
    }))
}
