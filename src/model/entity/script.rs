use serde::{Deserialize, Serialize};
use sqlx::AssertSqlSafe;

use crate::{database::db::get_pool, model::entity::entity::Entity};

#[derive(Debug, Default, Deserialize, Serialize, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[repr(i32)]
#[serde(into = "i32", try_from = "i32")]
pub enum ScriptType {
    #[default]
    SHELL = 0,
}

impl From<ScriptType> for i32 {
    fn from(value: ScriptType) -> i32 {
        value as i32
    }
}

impl TryFrom<i32> for ScriptType {
    type Error = String;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::SHELL),
            _ => Err(format!("Enum val not found: {value}").to_string()),
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct Script {
    pub id: i64,
    #[sqlx(rename = "type")]
    pub typ: ScriptType,
    pub name: String,
    pub script: String,
}

impl Entity for Script {
    fn table_name() -> &'static str {
        "script"
    }

    async fn init_table() -> Result<(), sqlx::Error> {
        let sql = format!(
            r#"
            CREATE TABLE IF NOT EXISTS {} (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 name TEXT NOT NULL,
                 type INTEGER NOT NULL,
                 script TEXT NOT NULL
            );
            "#,
            Self::table_name(),
        );

        sqlx::query(AssertSqlSafe(sql))
            .execute(get_pool().await)
            .await?;

        Ok(())
    }

    async fn insert(entity: &mut Self) -> Result<(), sqlx::Error> {
        let insert_result = sqlx::query("INSERT INTO script (name, type, script) VALUES (?, ?, ?)")
            .bind(&entity.name)
            .bind(&entity.typ)
            .bind(&entity.script)
            .execute(get_pool().await)
            .await?;
        entity.id = insert_result.last_insert_rowid();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use sqlx::SqlitePool;

    use super::*;
    use crate::model::dto::script::{ScriptCreateQuery, ScriptPageQuery, ScriptPageRes};

    #[tokio::test]
    async fn script_sql_and_dto_roundtrip() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        let ddl = format!(
            r#"
            CREATE TABLE IF NOT EXISTS {} (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 name TEXT NOT NULL,
                 type INTEGER NOT NULL,
                 script TEXT NOT NULL
            );
            "#,
            Script::table_name(),
        );
        sqlx::query(AssertSqlSafe(ddl)).execute(&pool).await.unwrap();

        let query: ScriptCreateQuery =
            serde_json::from_str(r#"{"name":"init","type":0,"script":"echo ok"}"#).unwrap();
        assert_eq!(query.typ, ScriptType::SHELL);

        let default_query: ScriptCreateQuery =
            serde_json::from_str(r#"{"name":"default","script":"ls"}"#).unwrap();
        assert_eq!(default_query.typ, ScriptType::SHELL);

        let page_query: ScriptPageQuery = serde_json::from_str("{}").unwrap();
        assert_eq!(page_query.page, 1);
        assert_eq!(page_query.size, 10);

        let res = sqlx::query("INSERT INTO script (name, type, script) VALUES (?, ?, ?)")
            .bind(&query.name)
            .bind(&query.typ)
            .bind(&query.script)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(res.last_insert_rowid(), 1);

        let rows = sqlx::query_as::<_, Script>(
            r#"SELECT * FROM "script" ORDER BY id DESC LIMIT ? OFFSET ?;"#,
        )
        .bind(page_query.size)
        .bind((page_query.page - 1) * page_query.size)
        .fetch_all(&pool)
        .await
        .unwrap();

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, 1);
        assert_eq!(rows[0].typ, ScriptType::SHELL);
        assert_eq!(rows[0].name, "init");
        assert_eq!(rows[0].script, "echo ok");

        let page_res = ScriptPageRes {
            id: rows[0].id,
            typ: rows[0].typ,
            name: rows[0].name.clone(),
            script: rows[0].script.clone(),
        };
        let json = serde_json::to_value(&page_res).unwrap();
        assert_eq!(json["typ"], 0);
        assert_eq!(json["name"], "init");
        assert_eq!(json["script"], "echo ok");
    }
}
