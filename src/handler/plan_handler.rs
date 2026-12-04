use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, Query},
};

use crate::{
    error::app_error::AppError,
    model::{
        dto::{
            page::Page,
            plan::{
                ClientConfigGet, PlanCreateQuery, PlanCreateRes, PlanPageElm, PlanPageQuery,
                PlanSubQuery, PlanSubRes, PlanUsageQuery, PlanUsageRes,
            },
        },
        entity::{entity::Entity, plan::Plan, plan_node::PlanNode},
        extension::current_user::CurrentUser,
    },
};

pub async fn create(
    user: CurrentUser,
    Json(body): Json<PlanCreateQuery>,
) -> Result<Json<PlanCreateRes>, AppError> {
    let mut plan = Plan {
        id: -1,
        name: body.name,
        total: body.total,
    };

    Plan::insert(&mut plan).await?;
    PlanNode::insert_list(
        &body
            .nodes
            .iter()
            .map(|n| PlanNode {
                id: -1,
                plan_id: plan.id,
                node_id: n.id,
                usage: n.usage,
            })
            .collect::<Vec<_>>(),
    )
    .await?;

    Ok(Json(PlanCreateRes { id: plan.id }))
}

pub async fn page(
    user: CurrentUser,
    Query(params): Query<PlanPageQuery>,
) -> Result<Json<Page<PlanPageElm>>, AppError> {
    let plans = Plan::page(params.page, params.size, Plan::id_name(), "DESC").await?;
    let nodes =
        Plan::select_nodes_by_plans(&plans.iter().map(|p| p.id).collect::<HashSet<i64>>()).await?;

    Ok(Json(Page {
        data: todo!(),
        total: Plan::count().await?,
        page: params.page,
        page_size: params.size,
    }))
}

/**
 * Receive user info and plan id, and then return the client_config link.
 *  
 */
pub async fn subscribe(
    user: CurrentUser,
    Json(body): Json<PlanSubQuery>,
) -> Result<Json<PlanSubRes>, AppError> {
    if user.user_id == 0 {
        todo!()
    } else {
        todo!()
    }

    Ok(Json(PlanSubRes {}))
}

/**
 * When user visit client_config link, return the client config file.
 */
pub async fn get_client_config(
    Path(c_key): Path<String>,
    Query(params): Query<ClientConfigGet>,
) -> Result<String, AppError> {
    todo!()
}

pub async fn usage(Query(params): Query<PlanUsageQuery>) -> Result<Json<PlanUsageRes>, AppError> {
    todo!()
}
