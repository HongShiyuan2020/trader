
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WSBlock {
    Connected { id: String },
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
