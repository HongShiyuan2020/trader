use std::fmt::Debug;

use sqlx::{AssertSqlSafe, FromRow};
use tracing::debug;

use crate::{database::db::{DBRow, get_pool}, model::entity};

pub trait Entity: Sized {
    fn table_name() -> &'static str;
    fn id_name() -> &'static str {
        "id"
    }
    fn batch_size() -> usize {
        1000
    }

    async fn init_table() -> Result<(), sqlx::Error>;
    async  fn update(entity: &Self) -> Result<(), sqlx::Error> {
        todo!()
    }
    async fn insert(entity: &mut Self) -> Result<(), sqlx::Error>;
    async fn insert_list(entities: &[Self]) -> Result<(), sqlx::Error> {
        todo!()
    }
    async fn list_all() -> Result<Vec<Self>, sqlx::Error>
    where
        Self: for<'r> FromRow<'r, DBRow> + Send + Unpin,
    {
        let sql = format!(
            "SELECT * FROM \"{}\" ORDER BY \"{}\" DESC;",
            Self::table_name(),
            Self::id_name()
        );
        let objs = sqlx::query_as::<_, Self>(AssertSqlSafe(sql))
            .fetch_all(get_pool().await)
            .await?;
        Ok(objs)
    }

    async fn count() -> Result<i64, sqlx::Error> {
        let sql = format!("SELECT count(*) FROM \"{}\";", Self::table_name());
        let count: i64 = sqlx::query_scalar(AssertSqlSafe(sql))
            .fetch_one(get_pool().await)
            .await?;
        return Ok(count);
    }

    async fn page(
        page: i64,
        size: i64,
        order_by: &str,
        order: &str,
    ) -> Result<Vec<Self>, sqlx::Error>
    where
        Self: for<'r> FromRow<'r, DBRow> + Send + Unpin + Debug,
    {
        let sql = format!(
            r#"
            SELECT * FROM "{}" 
            ORDER BY {} {}
            LIMIT ? OFFSET ?; 
            "#,
            Self::table_name(),
            order_by,
            order,
        );

        let objs = sqlx::query_as::<_, Self>(AssertSqlSafe(sql))
            .bind(size)
            .bind((page - 1) * size)
            .fetch_all(get_pool().await)
            .await?;
        debug!("{:#?}", objs);
        Ok(objs)
    }

    async fn query_by_id(id: &i64) -> Result<Option<Self>, sqlx::Error>
    where
        Self: for<'r> FromRow<'r, DBRow> + Send + Unpin,
    {
        let sql = format!(
            "SELECT * FROM \"{}\" WHERE \"{}\"=?;",
            Self::table_name(),
            Self::id_name()
        );
        let obj = sqlx::query_as::<_, Self>(AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(get_pool().await)
            .await?;

        Ok(obj)
    }
}
