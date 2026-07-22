use tauri::State;

use crate::batch_processing::persistence::JobLogEntry;
use crate::batch_processing::{JobInfo, QueueCommand, QueueInfo};
use crate::error::AppResult;
use crate::state::AppState;

/// Get queue summary information
#[tauri::command]
pub async fn get_queue_info(state: State<'_, AppState>) -> AppResult<QueueInfo> {
    Ok(state.batch_queue.get_queue_info().await)
}

/// List all jobs in the queue
#[tauri::command]
pub async fn list_queue_jobs(state: State<'_, AppState>) -> AppResult<Vec<JobInfo>> {
    // Merge in-memory jobs with persisted jobs
    let persisted = state.batch_persistence.load_jobs().await?;
    // Return persisted jobs for now (the worker will sync them)
    Ok(persisted)
}

/// Add a new batch job to the queue
#[tauri::command]
pub async fn add_batch_job(
    state: State<'_, AppState>,
    job_type: String,
    comic_id: i64,
    page_start: Option<i32>,
    page_end: Option<i32>,
    priority: Option<i32>,
) -> AppResult<JobInfo> {
    use std::time::{SystemTime, UNIX_EPOCH};

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let jt = crate::batch_processing::JobType::from_str(&job_type).ok_or_else(|| {
        crate::error::AppError::ValidationError(format!("Invalid job type: {}", job_type))
    })?;

    // Determine total items (pages)
    let total_items = match (page_start, page_end) {
        (Some(start), Some(end)) if end >= start => (end - start + 1) as i64,
        _ => {
            // Query total pages from DB
            let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM pages WHERE comic_id = ?")
                .bind(comic_id)
                .fetch_one(&state.db)
                .await?;
            count.0
        }
    };

    // Generate a unique job ID
    let job_id = format!("{}_{}_{}", jt.as_str(), comic_id, now);

    // Get the label for display
    let comic_label: Option<String> = sqlx::query_scalar("SELECT title FROM comics WHERE id = ?")
        .bind(comic_id)
        .fetch_optional(&state.db)
        .await?;

    let display_name = comic_label.unwrap_or_else(|| format!("Comic #{}", comic_id));

    let job = JobInfo {
        id: job_id.clone(),
        job_type: jt,
        status: crate::batch_processing::JobStatus::Queued,
        priority: priority.unwrap_or(0),
        retry_count: 0,
        max_retries: 3,
        comic_id: Some(comic_id),
        page_start,
        page_end,
        total_items,
        completed_items: 0,
        failed_items: 0,
        current_item: None,
        created_at: format!("{}", now),
        started_at: None,
        finished_at: None,
        duration_secs: None,
        error_message: None,
        config_json: None,
    };

    // Add to in-memory queue
    state.batch_queue.add_job(job.clone()).await;

    // Persist to database
    state.batch_persistence.insert_job(&job).await?;

    // Log the creation
    let _ = state
        .batch_persistence
        .add_log(
            &job_id,
            "info",
            &format!("Created {} job for {}", jt.display_name(), display_name),
            None,
        )
        .await;

    Ok(job)
}

/// Start processing the queue
#[tauri::command]
pub async fn start_batch_queue(state: State<'_, AppState>) -> AppResult<()> {
    let cmd = QueueCommand::Start;
    state.batch_queue.process_command(cmd).await;
    // Ensure worker is running
    if !state.batch_worker.is_running().await {
        state.batch_worker.start().await;
    }
    Ok(())
}

/// Pause the queue
#[tauri::command]
pub async fn pause_batch_queue(state: State<'_, AppState>) -> AppResult<()> {
    let cmd = QueueCommand::Pause;
    state.batch_queue.process_command(cmd).await;
    Ok(())
}

/// Resume the queue
#[tauri::command]
pub async fn resume_batch_queue(state: State<'_, AppState>) -> AppResult<()> {
    let cmd = QueueCommand::Resume;
    state.batch_queue.process_command(cmd).await;
    Ok(())
}

/// Cancel a specific job
#[tauri::command]
pub async fn cancel_batch_job(state: State<'_, AppState>, job_id: String) -> AppResult<()> {
    let cmd = QueueCommand::Cancel {
        job_id: job_id.clone(),
    };
    state.batch_queue.process_command(cmd).await;

    // Update DB
    let _ = state
        .batch_persistence
        .update_job_status(&job_id, "cancelled", None, None)
        .await;

    Ok(())
}

/// Retry a failed job
#[tauri::command]
pub async fn retry_batch_job(state: State<'_, AppState>, job_id: String) -> AppResult<()> {
    let cmd = QueueCommand::RetryFailed {
        job_id: job_id.clone(),
    };
    state.batch_queue.process_command(cmd).await;

    // Update DB
    let _ = state
        .batch_persistence
        .update_job_status(&job_id, "queued", None, None)
        .await;

    Ok(())
}

/// Clear finished jobs
#[tauri::command]
pub async fn clear_finished_jobs(state: State<'_, AppState>) -> AppResult<()> {
    let cmd = QueueCommand::ClearFinished;
    state.batch_queue.process_command(cmd).await;

    // Clear from DB
    state.batch_persistence.clear_finished().await?;

    Ok(())
}

/// Get logs for a specific job
#[tauri::command]
pub async fn get_batch_job_logs(
    state: State<'_, AppState>,
    job_id: String,
) -> AppResult<Vec<JobLogEntry>> {
    state.batch_persistence.get_job_logs(&job_id).await
}

/// Get available job types
#[tauri::command]
pub async fn get_batch_job_types() -> AppResult<Vec<String>> {
    Ok(vec![
        "ocr".to_string(),
        "bubble_detection".to_string(),
        "translation".to_string(),
        "overlay_preparation".to_string(),
        "image_processing".to_string(),
    ])
}
