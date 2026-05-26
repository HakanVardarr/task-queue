mod routes;

use axum::{routing::get, routing::post, Router};
use routes::AppState;
use task_core::{Database, RedisClient};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let redis = RedisClient::new(&redis_url).await?;
    redis.ensure_group("jobs", "workers").await?;

    let db = Database::new(&db_url).await?;
    db.migrate().await?;

    let state = AppState { redis, db };

    let app = Router::new()
        .route("/jobs", post(routes::create_job))
        .route("/jobs/{id}", get(routes::get_job))
        .route("/metrics", get(metrics_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    info!("API listening on http://0.0.0.0:3000");

    axum::serve(listener, app).await?;

    Ok(())
}

async fn metrics_handler() -> String {
    use prometheus::Encoder;
    let encoder = prometheus::TextEncoder::new();
    let mut buffer = Vec::new();
    encoder.encode(&prometheus::gather(), &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}
