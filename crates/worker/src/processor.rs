use std::time::Instant;

use lettre::{
    message::header::ContentType, transport::smtp::authentication::Credentials, AsyncSmtpTransport,
    AsyncTransport, Message, Tokio1Executor,
};
use sqlx::types::chrono;
use task_core::{metrics, Job, JobPayload};
use tracing::info;

pub async fn process(job: &Job) -> anyhow::Result<()> {
    let job_type = match &job.payload {
        JobPayload::SendEmail { .. } => "send_email",
        JobPayload::WebhookDispatch { .. } => "webhook_dispatch",
        JobPayload::GenerateReport { .. } => "generate_report",
    };

    let start = Instant::now();
    let result = do_process(job).await;
    let duration = start.elapsed().as_secs_f64();
    let status = if result.is_ok() {
        "completed"
    } else {
        "failed"
    };

    task_core::metrics::job_duration()
        .with_label_values(&[job_type, status])
        .observe(duration);

    if result.is_err() {
        metrics::jobs_failed().with_label_values(&[job_type]).inc();
    }

    result
}

async fn do_process(job: &Job) -> anyhow::Result<()> {
    match &job.payload {
        JobPayload::SendEmail {
            from,
            to,
            subject,
            body,
        } => {
            info!(to = %to, subject = %subject, "Sending email");

            let default_from =
                std::env::var("SMTP_FROM").unwrap_or_else(|_| "noreply@taskqueue.dev".to_string());
            let from_addr = from.as_deref().unwrap_or(&default_from);

            let email = Message::builder()
                .from(from_addr.parse()?)
                .to(to.parse()?)
                .subject(subject)
                .header(ContentType::TEXT_PLAIN)
                .body(body.clone())?;

            let creds = Credentials::new(
                std::env::var("SMTP_USERNAME")?,
                std::env::var("SMTP_PASSWORD")?,
            );

            let host = std::env::var("SMTP_HOST")?;
            let port: u16 = std::env::var("SMTP_PORT")?.parse()?;

            let mailer = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host)?
                .port(port)
                .credentials(creds)
                .build();

            mailer.send(email).await?;

            info!(to = %to, "Email sent");
        }
        JobPayload::WebhookDispatch {
            url,
            payload,
            secret,
        } => {
            info!(url = %url, "Dispatching webhook");

            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()?;

            let mut request = client.post(url.as_str()).json(payload);

            if let Some(secret) = secret {
                request = request.header("X-Webhook-Secret", secret.as_str());
            }

            let response = request.send().await?;
            let status = response.status();

            if !status.is_success() {
                anyhow::bail!("Webhook returned non-2xx status: {}", status);
            }

            info!(url = %url, status = %status, "Webhook dispatched");
        }
        JobPayload::GenerateReport {
            user_id,
            date_range,
            format,
        } => {
            info!(user_id = %user_id, format = %format, "Generating report");

            let db_url = std::env::var("DATABASE_URL")?;
            let pool = sqlx::PgPool::connect(&db_url).await?;

            let date = chrono::NaiveDate::parse_from_str(date_range, "%Y-%m-%d")
                .map_err(|e| anyhow::anyhow!("Invalid date_range format: {}", e))?;

            let rows = sqlx::query!(
                r#"
                SELECT id, status, retry_count, created_at, updated_at
                FROM jobs
                WHERE created_at::date = $1
                "#,
                date,
            )
            .fetch_all(&pool)
            .await?;

            let output_path = format!("/tmp/report_{}_{}.csv", user_id, date_range);

            match format.as_str() {
                "csv" => {
                    let mut writer = csv::Writer::from_path(&output_path)?;

                    writer.write_record([
                        "id",
                        "status",
                        "retry_count",
                        "created_at",
                        "updated_at",
                    ])?;

                    for row in &rows {
                        writer.write_record(&[
                            row.id.to_string(),
                            row.status.clone(),
                            row.retry_count.to_string(),
                            row.created_at.to_string(),
                            row.updated_at.to_string(),
                        ])?;
                    }

                    writer.flush()?;
                }
                "json" => {
                    let json: Vec<serde_json::Value> = rows
                        .iter()
                        .map(|r| {
                            serde_json::json!({
                                "id":          r.id,
                                "status":      r.status,
                                "retry_count": r.retry_count,
                                "created_at":  r.created_at,
                                "updated_at":  r.updated_at,
                            })
                        })
                        .collect();

                    let content = serde_json::to_string_pretty(&json)?;
                    std::fs::write(output_path.replace(".csv", ".json"), content)?;
                }
                _ => anyhow::bail!("Unsupported format: {}", format),
            }

            info!(user_id = %user_id, path = %output_path, rows = rows.len(), "Report generated");
        }
    }
    Ok(())
}
