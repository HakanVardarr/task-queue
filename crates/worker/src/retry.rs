use task_core::{Database, Job, JobStatus, RedisClient};
use tracing::{error, warn};

const STREAM: &str = "jobs";
const DLQ_STREAM: &str = "jobs_dlq";
const GROUP: &str = "workers";

pub async fn handle_failure(
    redis: &RedisClient,
    db: &Database,
    job: &Job,
    stream_id: &str,
    err: &str,
) {
    let retry_count = match db.increment_retry(job.id, err.to_string()).await {
        Ok(c) => c,
        Err(e) => {
            error!(job_id = %job.id, error = %e, "Failed to increment retry count");
            return;
        }
    };

    if retry_count >= job.max_retries {
        // Max retry aşıldı — DLQ'ya taşı
        warn!(
            job_id = %job.id,
            retry_count = retry_count,
            "Max retries exceeded, moving to DLQ"
        );

        let payload = match serde_json::to_string(job) {
            Ok(p) => p,
            Err(e) => {
                error!(job_id = %job.id, error = %e, "Failed to serialize job for DLQ");
                return;
            }
        };

        if let Err(e) = redis.publish_job(DLQ_STREAM, &payload).await {
            error!(job_id = %job.id, error = %e, "Failed to publish to DLQ");
        }

        let _ = db
            .update_job_status(job.id, JobStatus::Dead, Some(err.to_string()))
            .await;

        // Ana stream'den sil
        let _ = redis.ack(STREAM, GROUP, stream_id).await;
    } else {
        // Retry — exponential backoff
        let backoff = 2u64.pow(retry_count);
        warn!(
            job_id = %job.id,
            retry_count = retry_count,
            backoff_secs = backoff,
            "Job failed, retrying after backoff"
        );

        tokio::time::sleep(tokio::time::Duration::from_secs(backoff)).await;

        let payload = match serde_json::to_string(job) {
            Ok(p) => p,
            Err(e) => {
                error!(job_id = %job.id, error = %e, "Failed to serialize job for retry");
                return;
            }
        };

        if let Err(e) = redis.publish_job(STREAM, &payload).await {
            error!(job_id = %job.id, error = %e, "Failed to requeue job");
            return;
        }

        // Eski mesajı stream'den kaldır
        let _ = redis.ack(STREAM, GROUP, stream_id).await;
    }
}
