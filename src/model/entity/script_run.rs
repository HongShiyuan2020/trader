use chrono::{DateTime, Utc};

use crate::model::entity::entity::Entity;



#[derive(Debug, sqlx::FromRow)]
pub struct ScriptRun {
    pub id: i64,
    pub server_id: i64,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<u32>,
    pub run_at: DateTime<Utc>,
}

impl Entity for ScriptRun {
    fn table_name() -> &'static str {
        "script_run"
    }

    async fn init_table() -> Result<(), sqlx::Error> {
        todo!() 
    }

    async fn insert(entity: &mut Self) -> Result<(), sqlx::Error> {
        todo!()
    }
}
