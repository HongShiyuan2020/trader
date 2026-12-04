use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeCreateQuery {
    pub server_id: i64,
    pub node_name: String,
    #[serde(default = "default_node_type")]
    pub node_type: String,
    pub script_id: i64,
    pub key_id: Option<i64>,
}

fn default_node_type() -> String {
    "hysteria2".to_string()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeCreateRes {
    pub id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodePageQuery {
    pub page: i64,
    pub size: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeHealthRes {
    pub id: i64,
    pub is_health: bool,
}
