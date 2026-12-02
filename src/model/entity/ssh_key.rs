use sqlx::AssertSqlSafe;

use crate::{database::db::get_pool, model::entity::entity::Entity};

#[derive(Debug, sqlx::FromRow)]
pub struct SSHKey {
    pub id: i64,
    pub pub_key: String,
    pri_key: String,
}

impl SSHKey {
    pub fn new(pub_key: &str, pri_key: &str) -> Self {
        SSHKey {
            id: -1,
            pub_key: pub_key.to_string(),
            pri_key: pri_key.to_string(),
        }
    }

    pub fn get_pri_key(&self) -> &str {
        self.pri_key.as_str()
    }
}

impl Entity for SSHKey {
    fn table_name() -> &'static str {
        "ssh_key"
    }

    async fn init_table() -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS ssh_key (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                pub_key TEXT NOT NULL,
                pri_key TEXT NOT NULL
            )
            "#,
        )
        .execute(get_pool().await)
        .await?;
        Ok(())
    }

    async fn insert(entity: &mut Self) -> Result<(), sqlx::Error> {
        let sql = format!("INSERT INTO {} (pub_key, pri_key) VALUES (?, ?)", Self::table_name());
        let insert_result = sqlx::query(AssertSqlSafe(sql))
            .bind(&entity.pub_key)
            .bind(&entity.pri_key)
            .execute(get_pool().await)
            .await?;
        entity.id = insert_result.last_insert_rowid();
        Ok(())
    }
}
