use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct UserCreateQuery {
    pub name: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserCreateRes {
    pub id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserPageQuery {
    pub page: i64,
    pub size: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserPageRes {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserLoginQuery {
    pub user: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserLoginRes {
    pub token: String,
}
