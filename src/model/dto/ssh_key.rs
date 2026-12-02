use serde::{Deserialize, Serialize};


#[derive(Debug, Serialize, Deserialize)]
pub struct SSHKeyCreateQuery {
    pub comment: String,

}

#[derive(Debug, Serialize, Deserialize)]
pub struct SSHKeyCreateRes {
    pub id: i64,
    pub pub_key: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SSHKeyPageQuery {
    pub page: i64,
    pub size: i64,
}

impl Default for SSHKeyPageQuery {
    fn default() -> Self {
        Self { page: 1, size: 10 }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SSHKeyPageRes {
    pub id: i64,
    pub pub_key: String,
}


