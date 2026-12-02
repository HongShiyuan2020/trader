use axum::{
    Json,
    extract::{Path, Query},
    http::StatusCode,
};
use sqlx::encode::IsNull::No;

use crate::{
    error::app_error::AppError,
    model::{
        dto::{
            page::Page,
            server::{
                ServerCreateAns, ServerCreateQuery, ServerHealthRes, ServerPageAns, ServerPageQuery,
            },
        },
        entity::{entity::Entity, server::Server},
        extension::current_user::CurrentUser,
    },
    util::net::ping::{PingParam, ping},
};

/**
 *　新建服务器
 */
pub async fn create(
    user: CurrentUser,
    Json(payload): Json<ServerCreateQuery>,
) -> Result<(StatusCode, Json<ServerCreateAns>), AppError> {
    let mut record = Server {
        id: 0,
        name: payload.name,
        ip: payload.ip,
        domain: None,
        ssh_port: 22,
        ssh_user: payload.ssh_user,
        ssh_password: payload.ssh_password,
        pub_key: None,
    };
    Server::insert(&mut record).await?;

    Ok((StatusCode::CREATED, Json(ServerCreateAns { id: record.id })))
}

/**
 * 检查服务器能否 ping 通
 */
pub async fn health_check(
    user: CurrentUser,
    Path(server_id): Path<i64>,
) -> Result<(StatusCode, Json<ServerHealthRes>), AppError> {
    let server: Server = Server::query_by_id(&server_id)
        .await?
        .ok_or(AppError::SQLError("Oops! Sth. was Wrong!".to_string()))?;

    let ping_res = ping(PingParam {
        ip: &server.ip,
        port: None,
    })
    .await;

    Ok((
        StatusCode::OK,
        Json(ServerHealthRes {
            server_id: server_id,
            cost: ping_res.cost,
            is_reachable: ping_res.is_reachable,
        }),
    ))
}

/**
 * 分页查询服务器
 */
pub async fn page(
    user: CurrentUser,
    Query(params): Query<ServerPageQuery>,
) -> Result<(StatusCode, Json<Page<ServerPageAns>>), AppError> {
    Ok((
        StatusCode::OK,
        Json(Page {
            data: Server::page(&params)
                .await?
                .into_iter()
                .map(|e| ServerPageAns {
                    id: e.id,
                    name: e.name,
                    ip: e.ip,
                    domain: e.domain,
                    ssh_port: e.ssh_port,
                    ssh_user: e.ssh_user,
                    ssh_password: e.ssh_password,
                })
                .collect(),
            total: Server::count().await?,
            page: params.page,
            page_size: params.size,
        }),
    ))
}
