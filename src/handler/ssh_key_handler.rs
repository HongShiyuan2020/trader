use axum::{Json, extract::Query};

use crate::{
    error::app_error::AppError,
    model::{
        dto::{
            page::Page,
            ssh_key::{SSHKeyCreateQuery, SSHKeyCreateRes, SSHKeyPageQuery, SSHKeyPageRes},
        },
        entity::{entity::Entity, ssh_key::SSHKey},
        extension::current_user::CurrentUser,
    },
    util::net::ssh::generate_ssh_key,
};

pub async fn create(
    user: CurrentUser,
    Json(body): Json<SSHKeyCreateQuery>,
) -> Result<Json<SSHKeyCreateRes>, AppError> {
    if user.user_id != 1 {
        return Err(AppError::UnauthorizationError("No Authority!".to_string()));
    }

    let (pri_key, pub_key) = generate_ssh_key(body.comment.as_str()).await?;
    let mut ssh_key = SSHKey::new(&pub_key, &pri_key);
    SSHKey::insert(&mut ssh_key).await?;

    Ok(Json(SSHKeyCreateRes { 
        id: ssh_key.id,
        pub_key: pub_key,
    }))
}

pub async fn page(
    user: CurrentUser,
    Query(params): Query<SSHKeyPageQuery>,
) -> Result<Json<Page<SSHKeyPageRes>>, AppError> {
    if user.user_id != 1 {
        return Err(AppError::UnauthorizationError("No Authority!".to_string()));
    }

    Ok(Json(Page {
        data: SSHKey::page(params.page, params.size, SSHKey::id_name(), "DESC")
            .await?
            .into_iter()
            .map(|v| SSHKeyPageRes {
                id: v.id,
                pub_key: v.pub_key,
            })
            .collect(),
        total: SSHKey::count().await?,
        page: params.page,
        page_size: params.size,
    }))
}
