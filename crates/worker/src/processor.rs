use task_core::{Job, JobPayload};
use tracing::info;

pub async fn process(job: &Job) -> anyhow::Result<()> {
    match &job.payload {
        JobPayload::SendEmail { to, subject, .. } => {
            info!(to = %to, subject = %subject, "Sending email");
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            info!(to = %to, "Email sent");
        }
        JobPayload::WebhookDispatch { url, .. } => {
            info!(url = %url, "Dispatching webhook");
            tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
            info!(url = %url, "Webhook dispatched");
        }
        JobPayload::GenerateReport {
            user_id, format, ..
        } => {
            info!(user_id = %user_id, format = %format, "Generating report");
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            info!(user_id = %user_id, "Report generated");
        }
    }
    Ok(())
}
