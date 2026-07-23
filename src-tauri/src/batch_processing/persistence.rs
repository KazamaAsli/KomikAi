use sqlx::SqlitePool;

use crate::batch_processing::{JobInfo, JobStatus, JobType};
use crate::error::AppResult;

/// Handles database persistence for batch jobs
pub struct BatchPersistence {
    db: SqlitePool,
}

impl BatchPersistence {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }

    /// Insert a new job into the database
    pub async fn insert_job(&self, job: &JobInfo) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO batch_jobs
               (id, job_type, status, priority, retry_count, max_retries,
                comic_id, page_start, page_end,
                total_items, completed_items, failed_items, current_item,
                created_at, error_message, config_json)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(&job.id)
        .bind(job.job_type.as_str())
        .bind(job.status.as_str())
        .bind(job.priority)
        .bind(job.retry_count)
        .bind(job.max_retries)
        .bind(job.comic_id)
        .bind(job.page_start)
        .bind(job.page_end)
        .bind(job.total_items)
        .bind(job.completed_items)
        .bind(job.failed_items)
        .bind(&job.current_item)
        .bind(&job.created_at)
        .bind(&job.error_message)
        .bind(&job.config_json)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    /// Update job status in the database
    pub async fn update_job_status(
        &self,
        job_id: &str,
        status: &str,
        duration_secs: Option<f64>,
        error_message: Option<&str>,
    ) -> AppResult<()> {
        let now = chrono_now();
        match status {
            "running" => {
                sqlx::query("UPDATE batch_jobs SET status = ?, started_at = ? WHERE id = ?")
                    .bind(status)
                    .bind(&now)
                    .bind(job_id)
                    .execute(&self.db)
                    .await?;
            }
            s if s == "completed" || s == "failed" || s == "cancelled" => {
                sqlx::query(
                    "UPDATE batch_jobs SET status = ?, finished_at = ?, duration_secs = ?, error_message = ? WHERE id = ?",
                )
                .bind(s)
                .bind(&now)
                .bind(duration_secs)
                .bind(error_message)
                .bind(job_id)
                .execute(&self.db)
                .await?;
            }
            _ => {
                sqlx::query("UPDATE batch_jobs SET status = ?, error_message = ? WHERE id = ?")
                    .bind(status)
                    .bind(error_message)
                    .bind(job_id)
                    .execute(&self.db)
                    .await?;
            }
        }
        Ok(())
    }

    /// Update job progress
    pub async fn update_job_progress(
        &self,
        job_id: &str,
        completed: i64,
        failed: i64,
        current_item: Option<&str>,
    ) -> AppResult<()> {
        sqlx::query(
            "UPDATE batch_jobs SET completed_items = ?, failed_items = ?, current_item = ? WHERE id = ?",
        )
        .bind(completed)
        .bind(failed)
        .bind(current_item)
        .bind(job_id)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    /// Load all jobs from the database
    pub async fn load_jobs(&self) -> AppResult<Vec<JobInfo>> {
        let rows = sqlx::query_as::<_, JobRow>(
            r#"SELECT id, job_type, status, priority, retry_count, max_retries,
                      comic_id, page_start, page_end,
                      total_items, completed_items, failed_items, current_item,
                      created_at, started_at, finished_at, duration_secs,
                      error_message, config_json
               FROM batch_jobs
               ORDER BY priority DESC, created_at DESC"#,
        )
        .fetch_all(&self.db)
        .await?;

        let jobs = rows
            .into_iter()
            .filter_map(|r| {
                let job_type = JobType::from_str(&r.job_type)?;
                let status = JobStatus::from_str(&r.status)?;
                Some(JobInfo {
                    id: r.id,
                    job_type,
                    status,
                    priority: r.priority,
                    retry_count: r.retry_count,
                    max_retries: r.max_retries,
                    comic_id: r.comic_id,
                    page_start: r.page_start,
                    page_end: r.page_end,
                    total_items: r.total_items,
                    completed_items: r.completed_items,
                    failed_items: r.failed_items,
                    current_item: r.current_item,
                    created_at: r.created_at,
                    started_at: r.started_at,
                    finished_at: r.finished_at,
                    duration_secs: r.duration_secs,
                    error_message: r.error_message,
                    config_json: r.config_json,
                })
            })
            .collect();

        Ok(jobs)
    }

    /// Delete finished jobs
    pub async fn clear_finished(&self) -> AppResult<()> {
        sqlx::raw_sql(
            "DELETE FROM batch_jobs WHERE status IN ('completed', 'failed', 'cancelled')",
        )
        .execute(&self.db)
        .await?;
        Ok(())
    }

    /// Add a log entry for a job
    pub async fn add_log(
        &self,
        job_id: &str,
        level: &str,
        message: &str,
        item_info: Option<&str>,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO batch_job_logs (job_id, level, message, item_info) VALUES (?, ?, ?, ?)",
        )
        .bind(job_id)
        .bind(level)
        .bind(message)
        .bind(item_info)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    /// Get logs for a job
    pub async fn get_job_logs(&self, job_id: &str) -> AppResult<Vec<JobLogEntry>> {
        let rows = sqlx::query_as::<_, LogRow>(
            "SELECT id, job_id, level, message, item_info, created_at FROM batch_job_logs WHERE job_id = ? ORDER BY created_at",
        )
        .bind(job_id)
        .fetch_all(&self.db)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| JobLogEntry {
                id: r.id,
                level: r.level,
                message: r.message,
                item_info: r.item_info,
                created_at: r.created_at,
            })
            .collect())
    }
}

/// Generate a consistent epoch-seconds timestamp
fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}", now.as_secs())
}

#[derive(Debug, sqlx::FromRow)]
struct JobRow {
    id: String,
    job_type: String,
    status: String,
    priority: i32,
    retry_count: i32,
    max_retries: i32,
    comic_id: Option<i64>,
    page_start: Option<i32>,
    page_end: Option<i32>,
    total_items: i64,
    completed_items: i64,
    failed_items: i64,
    current_item: Option<String>,
    created_at: String,
    started_at: Option<String>,
    finished_at: Option<String>,
    duration_secs: Option<f64>,
    error_message: Option<String>,
    config_json: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct LogRow {
    id: i64,
    #[allow(dead_code)]
    job_id: String,
    level: String,
    message: String,
    item_info: Option<String>,
    created_at: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct JobLogEntry {
    pub id: i64,
    pub level: String,
    pub message: String,
    pub item_info: Option<String>,
    pub created_at: String,
}
