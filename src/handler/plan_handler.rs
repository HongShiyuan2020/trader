use axum::{Json, extract::{Path, Query}};

use crate::{
    error::app_error::AppError, model::{
        dto::{page::Page, plan::{
            ClientConfigGet, PlanCreateQuery, PlanCreateRes, PlanPageQuery,
            PlanSubQuery, PlanSubRes, PlanUsageQuery, PlanUsageRes,
        }}, entity::{entity::Entity, plan::Plan}, extension::current_user::CurrentUser,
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

    Ok(Json(PlanCreateRes {
        id: plan.id,
    }))
}

pub async fn page(
    user: CurrentUser,
    Query(params): Query<PlanPageQuery>,
) -> Result<Json<Page<Plan>>, AppError> {
    Ok(Json(Page {
        data: Plan::page(params.page, params.size, Plan::id_name(), "DESC").await?,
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

pub async fn usage(
    Query(params): Query<PlanUsageQuery>,
) -> Result<Json<PlanUsageRes>, AppError> {
    todo!()
}


