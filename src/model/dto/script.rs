use serde::{Deserialize, Serialize};

use crate::model::entity::script::ScriptType;

#[derive(Debug, Serialize, Deserialize)]
pub struct ScriptCreateQuery {
    pub name: String,
    #[serde(default, alias = "type")]
    pub typ: ScriptType,
    pub script: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScriptCreateRes {
    pub id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptPageQuery {
    pub page: i64,
    pub size: i64,
}

impl Default for ScriptPageQuery {
    fn default() -> Self {
        Self { page: 1, size: 10 }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScriptPageRes {
    pub id: i64,
    pub typ: ScriptType,
    pub name: String,
    pub script: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScriptUpdateQuery {
    pub id: i64,
    #[serde(alias = "type")]
    pub typ: ScriptType,
    pub name: String,
    pub script: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScriptUpdateRes {
    pub id: i64,
}
