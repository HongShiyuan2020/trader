use serde::{Deserialize, Serialize};

use crate::{database::db::get_pool, model::entity::entity::Entity};

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type, Deserialize, Serialize)]
#[repr(i32)]
#[serde(into = "i32", try_from = "i32")]
pub enum NodeStatus {
    Inited = 0,
    Created = 1,
    FailedCreated = 2,
    Running = 3,
    Stoped = 4,
}

impl From<NodeStatus> for i32 {
    fn from(value: NodeStatus) -> Self {
        value as i32
    }
}

impl TryFrom<i32> for NodeStatus {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(NodeStatus::Inited),
            1 => Ok(NodeStatus::Created),
            2 => Ok(NodeStatus::FailedCreated),
            3 => Ok(NodeStatus::Running),
            4 => Ok(NodeStatus::Stoped),
            _ => Err(format!("Enum val not found: {value}").to_string()),
        }
    }
}

#[derive(Debug, sqlx::FromRow, Deserialize, Serialize)]
pub struct Node {
    pub id: i64,
    pub name: String,
    pub server_id: i64,
    pub node_type: String,
    pub script_id: i64,
    pub status: NodeStatus,
}

impl Node {
    pub async fn update_status(id: &i64, status: &NodeStatus) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            UPDATE node SET status=? WHERE id=?;
            "#,
        )
        .bind(&status)
        .bind(&id)
        .execute(get_pool().await)
        .await?;
        Ok(())
    }
}

impl Entity for Node {
    fn table_name() -> &'static str {
        "node"
    }

    async fn init_table() -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS node (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                server_id INTEGER NOT NULL,
                node_type TEXT NOT NULL,
                script_id INTEGER NOT NULL,
                status INTEGER NOT NULL
            );
            "#,
        )
        .execute(get_pool().await)
        .await?;
        Ok(())
    }

    async fn insert(node: &mut Self) -> Result<(), sqlx::Error> {
        let insert_result = sqlx::query(
            "INSERT INTO node (name, server_id, node_type, script_id, status) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&node.name)
        .bind(&node.server_id)
        .bind(&node.node_type)
        .bind(&node.script_id)
        .bind(&node.status)
        .execute(get_pool().await)
        .await?;
        node.id = insert_result.last_insert_rowid();
        Ok(())
    }
}
