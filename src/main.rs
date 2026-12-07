use std::env;

use dotenvy::dotenv;
use tracing::info;

use crate::{
    database::table::init_tables,
    log::log::init_logger,
    router::router::router,
};

mod database;
mod error;
mod handler;
mod log;
mod model;
mod router;
mod util;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let ip = env::var("IP").expect("Please setting IP in .env!");
    let port: i32 = env::var("PORT")
        .unwrap()
        .parse()
        .expect("Please checking PORT in .env!");

    info!("Loggin init...");
    init_logger().await;

    info!("Database init...");
    init_tables().await;

    info!("Application is starting...");

    let app = router().await;

    let listener = tokio::net::TcpListener::bind(format!("{ip}:{port}"))
        .await
        .unwrap();

    info!("Server is running at http://{ip}:{port}");

    axum::serve(listener, app).await.unwrap();
}
