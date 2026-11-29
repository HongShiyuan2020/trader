
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeCreateQuery {
    pub server_id: i64,
    pub node_name: String,
    #[serde(default = "default_node_type")]
    pub node_type: String,
}

fn default_node_type() -> String {
    "hysteria2".to_string()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeCreateRes {
    pub id: i64,
}

