use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe};
use std::{
    collections::{HashMap},
};

use crate::{
    database::db::{DB, get_pool},
    model::{
        dto::plan::{PlanPageElm, PlanPageNode},
        entity::{
            entity::Entity,
            node::{Node, NodeStatus},
        },
    },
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
    pub async fn page_with_nodes(
        page: i64,
        size: i64,
        order_by: &str,
        order: &str,
    ) -> Result<Vec<PlanPageElm>, sqlx::Error> {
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

        let rows = sqlx::query_as::<_, PlanNodeRow>(AssertSqlSafe(sql))
            .fetch_all(get_pool().await)
            .await?;

        let mut groups_idxs: Vec<i64> = Vec::new();
        let mut groups: HashMap<i64, Vec<PlanNodeRow>> = HashMap::new();
        rows.into_iter().for_each(|e| {
            if let Some(last_idx) = groups_idxs.last() {
                if last_idx != &e.id {
                    groups_idxs.push(e.id);
                }
            } else {
                groups_idxs.push(e.id);
            }
            groups.entry(e.id).or_default().push(e);
        });

        Ok(groups_idxs
            .into_iter()
            .map(|i| {
                let mut elm = groups.remove(&i).unwrap();

                PlanPageElm {
                    plan_info: elm
                        .first_mut()
                        .map(|e| Plan {
                            id: e.id,
                            name: std::mem::take(&mut e.name),
                            total: e.total,
                        })
                        .unwrap(),
                    nodes: elm
                        .into_iter()
                        .map(|e| PlanPageNode {
                            id: e.node_id,
                            usage: e.node_usage,
                            name: e.node_name,
                            typ: e.node_type,
                            status: e.node_status,
                        })
                        .collect(),
                }
            })
            .collect::<Vec<_>>())
    }

    pub async fn select_by_user(
        uid: &i64,
        page: &i64,
        size: &i64,
    ) -> Result<Vec<Plan>, sqlx::Error> {
        let sql = format!(
            r#"
            SELECT p.* FROM 
            (SELECT * FROM user_plan WHERE user_id=? ORDER BY id DESC LIMIT ? OFFSET ?) AS up
            LEFT JOIN plan AS p ON p.id=up.plan_id
            ORDER BY up.id DESC;
            "#,
        );

        Ok(sqlx::query_as::<_, Plan>(AssertSqlSafe(sql))
            .bind(uid)
            .bind(size)
            .bind((page-1)*size)
            .fetch_all(get_pool().await)
            .await?)
    }

    pub async fn count_by_user(uid: &i64) -> Result<i64, sqlx::Error> {
        Ok(
            sqlx::query_scalar("SELECT count(*) FROM user_plan WHERE user_id=?;")
                .bind(uid)
                .fetch_one(get_pool().await)
                .await?,
        )
    }

    pub async fn node_by_plan(pid: &i64, page: &i64, size: &i64) -> Result<Vec<Node>, sqlx::Error> {
        Ok(sqlx::query_as::<_, Node>(
            r#"
            SELECT n.* FROM
            (SELECT * FROM plan_node WHERE plan_id=? ORDER BY id DESC LIMIT ? OFFSET ?) AS pn 
            LEFT JOIN node AS n ON n.id=pn.node_id
            ORDER BY pn.id DESC
            "#,
        )
        .bind(pid)
        .bind(size)
        .bind((page - 1) * size)
        .fetch_all(get_pool().await)
        .await?)
    }

    pub async fn node_count_by_plan(pid: &i64) -> Result<i64, sqlx::Error> {
        Ok(sqlx::query_scalar(
            r#"
            SELECT count(*) FROM plan_node WHERE plan_id=?;
            "#,
        )
        .bind(pid)
        .fetch_one(get_pool().await)
        .await?)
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
