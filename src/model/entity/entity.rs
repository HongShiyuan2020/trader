use sqlx::{AssertSqlSafe, FromRow};

use crate::database::db::{DBRow, get_pool};

pub trait Entity: Sized {
    fn table_name() -> &'static str;
    fn id_name() -> &'static str {
        "id"
    }

    async fn init_table() -> Result<(), sqlx::Error>;
    async fn insert(entity: &mut Self) -> Result<(), sqlx::Error>;
    async fn list_all() -> Result<Vec<Self>, sqlx::Error>;

    async fn count() -> Result<i64, sqlx::Error> {
        let sql = format!("SELECT count(*) FROM \"{}\";", Self::table_name());
        let count: i64 = sqlx::query_scalar(AssertSqlSafe(sql))
            .fetch_one(get_pool().await)
            .await?;
        return Ok(count);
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
        let obj = sqlx::query_as::<_, Self>(AssertSqlSafe(sql)).bind(id).fetch_optional(get_pool().await).await?;

        Ok(obj)
    }
}
