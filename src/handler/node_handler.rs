

use axum::Json;
use tracing::debug;

use crate::{error::app_error::AppError, model::{dto::node::{NodeCreateQuery, NodeCreateRes}, entity::{entity::Entity, server::Server}, extension::current_user::CurrentUser}};

/**
 * 创建节点：
 * 1. 创建结构体
 * 2. 登陆目标服务器
 * 3. 安装 hysteria2 （目前只需要支持这个）
 */
pub async fn create(user: CurrentUser,  Json(body): Json<NodeCreateQuery>) -> Result<Json<NodeCreateRes>, AppError> {
    let server: Server = Server::query_by_id(body.server_id).await?.ok_or(AppError::SQLError("Oops! Err!".to_string()))?;

    debug!("Server Info: {:#?}", server);
    
    

    Ok(Json(NodeCreateRes{
        id: 0 
    }))
}

pub async fn page() {}

pub async fn health() {}
