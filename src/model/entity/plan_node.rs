use sqlx::{QueryBuilder, Sqlite, pool};

use crate::{
    database::db::{DB, get_pool},
    model::entity::entity::Entity,
};

#[derive(Debug, sqlx::FromRow)]
pub struct PlanNode {
    pub id: i64,
    pub plan_id: i64,
    pub node_id: i64,
    pub usage: Option<i64>,
}

impl Entity for PlanNode {
    fn table_name() -> &'static str {
        "plan_node"
    }

    async fn init_table() -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS plan_node (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                plan_id INTEGER NOT NULL,
                node_id INTEGER NOT NULL,
                usage INTEGER DEFAULT NULL
            );
            "#,
        )
        .execute(get_pool().await)
        .await?;
        Ok(())
    }

    async fn insert(plan_node: &mut Self) -> Result<(), sqlx::Error> {
        let insert_result =
            sqlx::query("INSERT INTO plan_node (plan_id, node_id, usage) VALUES (?, ?, ?)")
                .bind(&plan_node.plan_id)
                .bind(&plan_node.node_id)
                .bind(&plan_node.usage)
                .execute(get_pool().await)
                .await?;
        plan_node.id = insert_result.last_insert_rowid();
        Ok(())
    }

    async fn insert_list(entities: &[Self]) -> Result<(), sqlx::Error> {
        if entities.is_empty() {
            return Ok(());
        }

        let mut tx = get_pool().await.begin().await?;
        for chunk in entities.chunks(Self::batch_size()) {
            let mut qb: QueryBuilder<DB> = QueryBuilder::new(format!(
                "INSERT INTO {} (plan_id, node_id, usage)",
                Self::table_name()
            ));
            qb.push_values(chunk, |mut b, e| {
                b.push_bind(&e.plan_id)
                    .push_bind(&e.node_id)
                    .push_bind(&e.usage);
            });

            qb.build().execute(&mut *tx).await?;
        }

        tx.commit().await?;

        Ok(())
    }
}
