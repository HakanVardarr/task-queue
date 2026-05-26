mod pool;
mod processor;

use task_core::RedisClient;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let worker_count: usize = std::env::var("WORKER_COUNT")
        .unwrap_or_else(|_| "4".to_string())
        .parse()
        .unwrap_or(4);

    let redis = RedisClient::new("redis://127.0.0.1:6379").await?;
    redis.ensure_group("jobs", "workers").await?;

    info!(worker_count = worker_count, "Starting workers...");

    let mut handles = Vec::new();

    for i in 0..worker_count {
        let redis = redis.clone();
        let worker_id = format!("worker-{}", i + 1);

        let handle = tokio::spawn(async move {
            if let Err(e) = pool::run(redis, worker_id.clone()).await {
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
