use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, QueryBuilder};
use std::collections::{HashMap, HashSet};

use crate::{
    database::db::{DB, get_pool}, model::entity::{entity::Entity, node::{Node, NodeStatus}},
};

#[derive(Debug, sqlx::FromRow, Serialize, Deserialize)]
pub struct Plan {
    pub id: i64,
    pub name: String,
    pub total: i64,
}

#[derive(Debug, sqlx::FromRow)]
pub struct PlanNodeRow {
    pub id: i64,
    pub name: String,
    pub total: i64,
    pub node_id: Option<i64>,
    pub node_usage: Option<i64>,
    pub node_name: Option<String>,
    pub node_type: Option<String>,
    pub node_status: Option<NodeStatus>,
}

impl Plan {
    pub async fn page_with_nodes(page: i64, size: i64, order_by: &str, order: &str) -> Result<(), > {
        let sql = format!(
            r#"
            SELECT p.id AS id, 
                   p.name AS name, 
                   p.total AS total, 
                   pn.node_id AS node_id,
                   pn.usage AS node_usage, 
                   n.name AS node_name, 
                   n.node_type AS node_type, 
                   n.status AS node_status
              FROM 
                (SELECT * FROM plan ORDER BY {} {} LIMIT {} OFFSET {}) AS p 
                LEFT JOIN  plan_node AS pn ON p.id=pn.plan_id
                LEFT JOIN node AS n ON pn.node_id=n.id
              ORDER BY p.{} DESC
            ;
            "#,
            order_by,
            order,
            size,
            (page - 1) * size,
            order_by,
        );

        sqlx::query_as::<_, PlanNodeRow>(AssertSqlSafe(sql))
            .fetch_all(get_pool().await)
            .await?
    }
}

impl Entity for Plan {
    fn table_name() -> &'static str {
        "plan"
    }

    async fn init_table() -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS plan (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                total INTEGER NOT NULL
            );
            "#,
        )
        .execute(get_pool().await)
        .await?;
        Ok(())
    }

    async fn insert(plan: &mut Self) -> Result<(), sqlx::Error> {
        let insert_result = sqlx::query("INSERT INTO plan (name, total) VALUES (?, ?)")
            .bind(&plan.name)
            .bind(plan.total)
            .execute(get_pool().await)
            .await?;
        plan.id = insert_result.last_insert_rowid();
        Ok(())
    }
}
