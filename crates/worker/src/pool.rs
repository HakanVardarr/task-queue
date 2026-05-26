use crate::processor;
use fred::prelude::*;
use fred::types::streams::XReadResponse;
use task_core::{Job, RedisClient};
use tracing::{error, info};

const STREAM: &str = "jobs";
const GROUP: &str = "workers";
const BATCH_SIZE: u64 = 1;
const BLOCK_MS: u64 = 2000;

pub async fn run(redis: RedisClient, worker_id: String) -> anyhow::Result<()> {
    let client = redis.client.clone();

    info!(worker_id = %worker_id, "Worker loop started");

    loop {
        let response: XReadResponse<String, String, String, String> = client
            .xreadgroup_map(
                GROUP,
                &worker_id,
                Some(BATCH_SIZE),
                Some(BLOCK_MS),
                false,
                STREAM,
                ">",
            )
            .await
            .unwrap_or_default();

        for (_stream, entries) in response {
            for (id, data) in entries {
                handle_entry(&redis, &worker_id, id, data).await;
            }
        }
    }
}

async fn handle_entry(
    redis: &RedisClient,
    worker_id: &str,
    id: String,
    data: std::collections::HashMap<String, String>,
) {
    let payload_str = match data.get("payload") {
        Some(p) => p.clone(),
        None => {
            error!(worker_id = %worker_id, stream_id = %id, "Missing payload");
            return;
        }
    };

    let job: Job = match serde_json::from_str(&payload_str) {
        Ok(j) => j,
        Err(e) => {
            error!(worker_id = %worker_id, stream_id = %id, error = %e, "Failed to deserialize job");
            return;
        }
    };

    info!(worker_id = %worker_id, job_id = %job.id, "Job received");

    match processor::process(&job).await {
        Ok(_) => {
            if let Err(e) = redis.ack(STREAM, GROUP, &id).await {
                error!(worker_id = %worker_id, job_id = %job.id, error = %e, "Failed to ack job");
                return;
            }
            info!(worker_id = %worker_id, job_id = %job.id, "Job completed");
        }
        Err(e) => {
            error!(worker_id = %worker_id, job_id = %job.id, error = %e, "Job failed");
        }
    }
}
