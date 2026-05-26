use crate::job::{Job, JobStatus};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct Database {
    pub pool: PgPool,
}

impl Database {
    pub async fn new(url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPool::connect(url).await?;
        Ok(Self { pool })
    }

    pub async fn migrate(&self) -> Result<(), sqlx::migrate::MigrateError> {
        sqlx::migrate!("../../migrations").run(&self.pool).await
    }

    pub async fn insert_job(&self, job: &Job) -> Result<(), sqlx::Error> {
        let payload = serde_json::to_value(&job.payload).unwrap();
        let status = format!("{:?}", job.status).to_lowercase();

        sqlx::query!(
            r#"
            INSERT INTO jobs (id, payload, status, retry_count, max_retries, last_error, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
            job.id,
            payload,
            status,
            job.retry_count as i32,
            job.max_retries as i32,
            job.last_error,
            job.created_at,
            job.updated_at,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_job_status(
        &self,
        id: Uuid,
        status: JobStatus,
        last_error: Option<String>,
    ) -> Result<(), sqlx::Error> {
        let status_str = format!("{:?}", status).to_lowercase();

        sqlx::query!(
            r#"
            UPDATE jobs
            SET status = $1, last_error = $2, updated_at = NOW()
            WHERE id = $3
            "#,
            status_str,
            last_error,
            id,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_job(&self, id: Uuid) -> Result<Option<serde_json::Value>, sqlx::Error> {
        let row = sqlx::query!(
            r#"
            SELECT id, payload, status, retry_count, max_retries, last_error, created_at, updated_at
            FROM jobs
            WHERE id = $1
            "#,
            id,
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| {
            serde_json::json!({
                "id":          r.id,
                "payload":     r.payload,
                "status":      r.status,
                "retry_count": r.retry_count,
                "max_retries": r.max_retries,
                "last_error":  r.last_error,
                "created_at":  r.created_at,
                "updated_at":  r.updated_at,
            })
        }))
    }

    pub async fn increment_retry(&self, id: Uuid, last_error: String) -> Result<u32, sqlx::Error> {
        let row = sqlx::query!(
            r#"
        UPDATE jobs
        SET retry_count = retry_count + 1,
            status      = 'failed',
            last_error  = $1,
            updated_at  = NOW()
        WHERE id = $2
        RETURNING retry_count
        "#,
            last_error,
            id,
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(row.retry_count as u32)
    }
}
