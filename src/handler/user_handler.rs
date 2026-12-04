use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, State},
};
use chrono::{TimeDelta, Utc};

use crate::{
    error::app_error::AppError,
    model::{
        dto::{
            page::Page,
            user::{
                UserCreateQuery, UserCreateRes, UserLoginQuery, UserLoginRes, UserPageQuery,
                UserPageRes,
            },
        },
        entity::{entity::Entity, user::User},
        extension::current_user::CurrentUser,
    },
    util::crypto::{jwt::JWTClient, rand::rand_str_with_time},
};

/**
 * Currently admin user logining are needed.
 * Only can added new user by exist admin user.
 */
pub async fn create(
    user: CurrentUser,
    Json(body): Json<UserCreateQuery>,
) -> Result<Json<UserCreateRes>, AppError> {
    let mut user = User {
        id: -1,
        name: body.name,
        password: body.password,
    };

    User::insert(&mut user).await?;

    Ok(Json(UserCreateRes { id: user.id }))
}

pub async fn page(
    user: CurrentUser,
    Query(params): Query<UserPageQuery>,
) -> Result<Json<Page<UserPageRes>>, AppError> {
    Ok(Json(Page {
        data: User::page(params.page, params.size, User::id_name(), "DESC")
            .await?
            .into_iter()
            .map(|v| UserPageRes {
                id: v.id,
                name: v.name,
            })
            .collect(),
        total: User::count().await?,
        page: params.page,
        page_size: params.size,
    }))
}

/**
 * Return the Jwt token.
 */
pub async fn login(
    State(jwt): State<Arc<JWTClient>>,
    Json(body): Json<UserLoginQuery>,
) -> Result<Json<UserLoginRes>, AppError> {
    let record = User::select_by_name(&body.user)
        .await?
        .ok_or(AppError::LoginError("Password or user name Err!".into()))?;
    if record.password != body.password {
        return Err(AppError::LoginError("Password or user name Err!".into()));
    }

    let now = Utc::now();

    let cur_user = CurrentUser {
        user_id: record.id,
        signed_at: now.timestamp(),
        session_id: rand_str_with_time(8).await,
        expeired_at: (now + TimeDelta::days(7)).timestamp(),
    };

    Ok(Json(UserLoginRes {
        token: jwt.encode(&cur_user).await?,
    }))
}
