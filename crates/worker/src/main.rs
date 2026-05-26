mod pool;
mod processor;
mod retry;

use task_core::{Database, RedisClient};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let worker_count: usize = std::env::var("WORKER_COUNT")
        .unwrap_or_else(|_| "4".to_string())
        .parse()
        .unwrap_or(4);

    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let redis = RedisClient::new(&redis_url).await?;
    redis.ensure_group("jobs", "workers").await?;

    let db = Database::new(&db_url).await?;

    info!(worker_count = worker_count, "Starting workers...");

    // Metrics server — ayrı task olarak çalışır
    tokio::spawn(async {
        metrics_server().await;
    });

    let mut handles = Vec::new();

    for i in 0..worker_count {
        let redis = redis.clone();
        let db = Database {
            pool: db.pool.clone(),
        };
        let worker_id = format!("worker-{}", i + 1);

        let handle = tokio::spawn(async move {
            if let Err(e) = pool::run(redis, db, worker_id.clone()).await {
                tracing::error!(worker_id = %worker_id, error = %e, "Worker crashed");
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.await?;
    }

    Ok(())
}

async fn metrics_server() {
    use axum::{routing::get, Router};

    let app = Router::new().route("/metrics", get(metrics_handler));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:9091").await.unwrap();
    tracing::info!("Worker metrics listening on http://0.0.0.0:9091/metrics");
    axum::serve(listener, app).await.unwrap();
}

async fn metrics_handler() -> String {
    use prometheus::Encoder;
    let encoder = prometheus::TextEncoder::new();
    let mut buffer = Vec::new();
    encoder.encode(&prometheus::gather(), &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}
