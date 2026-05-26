use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use task_core::{Job, JobPayload, RedisClient};
use tracing::info;

#[derive(Deserialize)]
pub struct CreateJobRequest {
    pub payload: JobPayload,
}

#[derive(Serialize)]
pub struct CreateJobResponse {
    pub id: String,
    pub status: String,
}

pub async fn create_job(
    State(redis): State<RedisClient>,
    Json(body): Json<CreateJobRequest>,
) -> Result<Json<CreateJobResponse>, StatusCode> {
    let job = Job::new(body.payload);
    let job_id = job.id.to_string();

    let payload_str = serde_json::to_string(&job).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    redis
        .publish_job("jobs", &payload_str)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    info!(job_id = %job_id, "Job created");

    Ok(Json(CreateJobResponse {
        id: job_id,
        status: "pending".to_string(),
    }))
}

pub async fn get_job(
    Path(id): Path<String>,
    State(_redis): State<RedisClient>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({
        "id": id,
        "status": "unknown",
        "message": "DB integration coming soon"
    })))
}
