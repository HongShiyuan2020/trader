use std::{env, path::Path, str::FromStr};

use sqlx::{
    Pool, Sqlite,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};
use tokio::{fs, sync::OnceCell};
use tracing::debug;

async fn create_sqlite_pool() -> Pool<Sqlite> {
    let db_url = env::var("DATABASE_URL").unwrap_or("sqlite:./db/trader.db".to_string());
    let real_path = &db_url.split_once(":").unwrap().1;
    let path = Path::new(real_path);

    debug!("{:#?}", path);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).await.unwrap();
        }
    }

    let options = SqliteConnectOptions::from_str(db_url.as_str())
        .unwrap()
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .unwrap();

    return pool;
}

static GLOBAL_DB_POOL: OnceCell<Pool<Sqlite>> = OnceCell::const_new();

pub type DB = Sqlite;
pub type DBRow = <DB as sqlx::Database>::Row;

pub async fn get_pool() -> &'static Pool<Sqlite> {
    GLOBAL_DB_POOL
        .get_or_init(|| async { create_sqlite_pool().await })
        .await
}
