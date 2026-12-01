use axum::{Json, extract::Query};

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

    Ok(Json(UserCreateRes {
        id: user.id,
    }))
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
pub async fn login(Json(body): Json<UserLoginQuery>) -> Result<Json<UserLoginRes>, AppError> {
    todo!()
}
