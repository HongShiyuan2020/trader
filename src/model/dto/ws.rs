use serde::{Deserialize, Serialize};

use crate::model::entity::node::NodeStatus;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WSBlock {
    Connected { id: String, status: u16 },
    NodeCreateStatus { status: NodeStatus, err: String },
    Exit { msg: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WSMessage {
    pub sessioin_id: String,
    pub block: WSBlock,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WSAuth {
    pub token: String,
}
