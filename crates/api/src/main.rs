mod routes;

use axum::{routing::get, routing::post, Router};
use task_core::RedisClient;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let redis = RedisClient::new("redis://127.0.0.1:6379").await?;
    redis.ensure_group("jobs", "workers").await?;

    let app = Router::new()
        .route("/jobs", post(routes::create_job))
        .route("/jobs/{id}", get(routes::get_job))
        .with_state(redis);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    info!("API listening on http://0.0.0.0:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
