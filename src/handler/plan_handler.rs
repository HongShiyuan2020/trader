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
                self, ClientConfigGet, NodePageByPlanQuery, PlanCreateQuery, PlanCreateRes,
                PlanPageByUserQuery, PlanPageElm, PlanPageQuery, PlanSubQuery, PlanSubRes,
                PlanUsageQuery, PlanUsageRes,
            },
        },
        entity::{
            entity::Entity, node::Node, plan::Plan, plan_node::PlanNode, user_plan::UserPlan,
        },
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
    let plans = Plan::page_with_nodes(params.page, params.size, Plan::id_name(), "DESC").await?;
    Ok(Json(Page {
        data: plans,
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
    if user.user_id == 1 {
        let exist = UserPlan::select_by_up(&body.uid.unwrap_or(user.user_id), &body.pid).await?;
        if exist.is_none() {
            UserPlan::insert(&mut UserPlan {
                id: -1,
                user_id: body.uid.unwrap_or(user.user_id),
                plan_id: body.pid,
            })
            .await?;
        }
    } else {
        return Ok(Json(PlanSubRes { success: false }));
    }

    Ok(Json(PlanSubRes { success: true }))
}

pub async fn get_plan_by_user(
    user: CurrentUser,
    Query(params): Query<PlanPageByUserQuery>,
) -> Result<Json<Page<Plan>>, AppError> {
    if user.user_id != params.uid && user.user_id != 1 {
        return Err(AppError::UnauthorizationError("No Authrity!".to_string()));
    }
    Ok(Json(Page {
        data: Plan::select_by_user(&params.uid, &params.page, &params.size).await?,
        total: Plan::count_by_user(&params.uid).await?,
        page: params.page,
        page_size: params.size,
    }))
}

pub async fn get_node_by_plan(
    user: CurrentUser,
    Query(params): Query<NodePageByPlanQuery>,
) -> Result<Json<Page<Node>>, AppError> {
    if user.user_id != 1 {
        return Err(AppError::UnauthorizationError("No Authrity!".to_string()));
    }

    Ok(Json(Page {
        data: Plan::node_by_plan(&params.pid, &params.page, &params.size).await?,
        total: Plan::node_count_by_plan(&params.pid).await?,
        page: params.page,
        page_size: params.size,
    }))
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
