use axum::{
    Json,
    extract::{Path, Query, State},
};
use tracing::debug;

use crate::{
    error::app_error::AppError,
    model::{
        dto::{
            node::{NodeCreateQuery, NodeCreateRes, NodeHealthRes, NodePageQuery},
            page::Page,
            ws,
        },
        entity::{
            entity::Entity,
            node::{Node, NodeStatus},
            script::Script,
            server::Server,
            ssh_key::SSHKey,
        },
        extension::current_user::CurrentUser,
        state::ws_state::WSManager,
    },
    util::{crypto::rand::rand_str, net::ssh::run_script_with_key},
};

/**
 * 创建节点：
 * 1. 创建结构体
 * 2. 登陆目标服务器
 * 3. 安装 hysteria2 （目前只需要支持这个）
 */
pub async fn create(
    user: CurrentUser,
    State(ws_manager): State<WSManager>,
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
        script_id: body.script_id,
    };

    let key: SSHKey;
    if let Some(key_id) = body.key_id {
        key = SSHKey::query_by_id(&key_id)
            .await?
            .ok_or(AppError::UnknownError("No Such SSH key!".to_string()))?;
    } else {
        return Err(AppError::UnknownError("No key!".to_string()));
    }

    let script = Script::query_by_id(&body.script_id)
        .await?
        .ok_or(AppError::UnknownError(
            "No Such Node Init Script!".to_string(),
        ))?;

    Node::insert(&mut node).await?;

    // 3. Run deploied script by ssh. (async)
    tokio::spawn(async move {
        let mut record_status = NodeStatus::Created;
        let mut err_info = String::new();
        let mut envs: Vec<(&str, &str)> = Vec::new();
        let pass = rand_str(32).await;
        envs.push(("DOMAIN", "oregon-001.us.gcp.drrr-sy.top"));
        envs.push(("MAIL", "abc@abc.com"));
        envs.push(("PASSWORD", pass.as_str()));

        if let Ok((out, err, code)) = run_script_with_key(
            (server.ip, server.ssh_port),
            server.ssh_user.as_str(),
            key.get_pri_key(),
            script.script.as_str(),
            Some(envs),
        )
        .await
        {
            debug!(out);
            debug!(err);
            debug!(code);

            if let Some(exit_code) = code {
                if exit_code != 0 {
                    record_status = NodeStatus::FailedCreated;
                    err_info.push_str(err.as_str());
                }
            } else {
            }
        } else {
            record_status = NodeStatus::FailedCreated;
        }

        ws_manager
            .send(
                &user.session_id,
                ws::WSMessage {
                    sessioin_id: user.session_id.clone(),
                    block: ws::WSBlock::NodeCreateStatus {
                        status: record_status,
                        err: err_info,
                    },
                },
            )
            .await;
        Node::update_status(&node.id, &record_status).await.unwrap();
    });

    // 4. Return the id of node.
    Ok(Json(NodeCreateRes { id: node.id }))
}

pub async fn recreate() -> Result<(), AppError> {
    todo!()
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
