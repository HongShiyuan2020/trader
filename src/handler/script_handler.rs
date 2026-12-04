use axum::{Json, extract::Query};

use crate::{
    error::app_error::AppError,
    model::{
        dto::{
            page::Page,
            script::{
                ScriptCreateQuery, ScriptCreateRes, ScriptPageQuery, ScriptPageRes,
                ScriptUpdateQuery, ScriptUpdateRes,
            },
        },
        entity::{entity::Entity, script::Script},
        extension::current_user::CurrentUser,
    },
};

pub async fn create(
    user: CurrentUser,
    Json(body): Json<ScriptCreateQuery>,
) -> Result<Json<ScriptCreateRes>, AppError> {
    if user.user_id != 1 {
        return Err(AppError::UnauthorizationError("No Authority!".to_string()));
    }

    let mut script = Script {
        id: -1,
        typ: body.typ,
        name: body.name,
        script: body.script,
    };
    Script::insert(&mut script).await?;

    Ok(Json(ScriptCreateRes { id: script.id }))
}

pub async fn page(
    user: CurrentUser,
    Query(params): Query<ScriptPageQuery>,
) -> Result<Json<Page<ScriptPageRes>>, AppError> {
    if user.user_id != 1 {
        return Err(AppError::UnauthorizationError("No Authority!".to_string()));
    }

    Ok(Json(Page {
        data: Script::page(params.page, params.size, Script::id_name(), "DESC")
            .await?
            .into_iter()
            .map(|v| ScriptPageRes {
                id: v.id,
                typ: v.typ,
                name: v.name,
                script: v.script,
            })
            .collect(),
        total: Script::count().await?,
        page: params.page,
        page_size: params.size,
    }))
}

pub async fn update(
    user: CurrentUser,
    Json(body): Json<ScriptUpdateQuery>,
) -> Result<Json<ScriptUpdateRes>, AppError> {
    if user.user_id != 1 {
        return Err(AppError::UnauthorizationError("No Authority!".to_string()));
    }

    let record = Script {
        id: body.id,
        typ: body.typ,
        name: body.name,
        script: body.script,
    };
    Script::update(&record).await?;

    Ok(Json(ScriptUpdateRes { id: body.id }))
}
