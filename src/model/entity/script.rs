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

    async fn update(entity: &Self) -> Result<(), sqlx::Error> {
        let sql = format!(
            r#"UPDATE {} SET type=?, name=?, script=? WHERE "{}"=?;"#,
            Self::table_name(),
            Self::id_name()
        );

        let res = sqlx::query(AssertSqlSafe(sql))
            .bind(&entity.typ)
            .bind(&entity.name)
            .bind(&entity.script)
            .bind(&entity.id)
            .execute(get_pool().await)
            .await?;
        
        if res.rows_affected() == 0 {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(())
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
