use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;
use task_core::{metrics, Database, Job, JobPayload, RedisClient};
use tracing::info;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub redis: RedisClient,
    pub db: Database,
}

#[derive(Deserialize)]
pub struct CreateJobRequest {
    pub payload: JobPayload,
}

pub async fn create_job(
    State(state): State<AppState>,
    Json(body): Json<CreateJobRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let job = Job::new(body.payload);
    let job_id = job.id;

    let job_type = match &job.payload {
        JobPayload::SendEmail { .. } => "send_email",
        JobPayload::WebhookDispatch { .. } => "webhook_dispatch",
        JobPayload::GenerateReport { .. } => "generate_report",
    };

    state
        .db
        .insert_job(&job)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let payload_str = serde_json::to_string(&job).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    state
        .redis
        .publish_job("jobs", &payload_str)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    metrics::jobs_total().with_label_values(&[job_type]).inc();

    info!(job_id = %job_id, job_type = %job_type, "Job created");

    Ok(Json(serde_json::json!({
        "id":     job_id,
        "status": "pending"
    })))
}

pub async fn get_job(
    Path(id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let job = state
        .db
        .get_job(id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(job))
}
