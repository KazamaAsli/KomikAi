use std::sync::Arc;

use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

use crate::batch_processing::persistence::BatchPersistence;
use crate::batch_processing::queue::QueueManager;
use crate::batch_processing::{JobInfo, JobStatus, QueueCommand};
use crate::error::AppResult;

/// Background worker that picks up and processes queued jobs
pub struct BackgroundWorker {
    queue: Arc<QueueManager>,
    persistence: Arc<BatchPersistence>,
    running: Arc<Mutex<bool>>,
}

impl BackgroundWorker {
    pub fn new(queue: Arc<QueueManager>, persistence: Arc<BatchPersistence>) -> Self {
        Self {
            queue,
            persistence,
            running: Arc::new(Mutex::new(false)),
        }
    }

    /// Start the background worker loop
    pub async fn start(&self) {
        let mut running = self.running.lock().await;
        if *running {
            return;
        }
        *running = true;
        drop(running);

        let queue = self.queue.clone();
        let persistence = self.persistence.clone();

        tokio::spawn(async move {
            loop {
                if queue.is_shutting_down() {
                    break;
                }

                // If paused, wait and check again
                if queue.is_paused() {
                    sleep(Duration::from_millis(500)).await;
                    continue;
                }

                // Process command channel
                {
                    let mut rx = queue.command_rx.lock().await;
                    while let Ok(cmd) = rx.try_recv() {
                        if matches!(&cmd, QueueCommand::Shutdown) {
                            // Shutdown is handled at the top of the loop
                        }
                        // Command will be processed by this same worker
                        // Re-process later via process_command
                        let _ = cmd;
                    }
                }

                // Pick next job
                let next_job = queue.next_queued_job().await;

                if let Some(job) = next_job {
                    // Mark as running
                    queue.update_job_status(&job.id, JobStatus::Running).await;
                    if let Err(e) = persistence
                        .update_job_status(&job.id, "running", None, None)
                        .await
                    {
                        tracing::error!("Failed to persist job status: {}", e);
                    }

                    // Process based on job type
                    let result = Self::execute_job(&job, &persistence).await;

                    // Mark as completed or failed
                    match result {
                        Ok(_) => {
                            queue.update_job_status(&job.id, JobStatus::Completed).await;
                            if let Err(e) = persistence
                                .update_job_status(&job.id, "completed", None, None)
                                .await
                            {
                                tracing::error!("Failed to persist job completion: {}", e);
                            }
                            let _ = persistence
                                .add_log(
                                    &job.id,
                                    "info",
                                    &format!(
                                        "Job {} completed successfully",
                                        job.job_type.as_str()
                                    ),
                                    None,
                                )
                                .await;
                        }
                        Err(e) => {
                            let new_retry = job.retry_count + 1;
                            if new_retry < job.max_retries {
                                // Retry
                                queue.update_job_status(&job.id, JobStatus::Queued).await;
                                if let Err(e2) = persistence
                                    .update_job_status(
                                        &job.id,
                                        "queued",
                                        None,
                                        Some(&e.to_string()),
                                    )
                                    .await
                                {
                                    tracing::error!("Failed to persist retry: {}", e2);
                                }
                            } else {
                                queue.update_job_status(&job.id, JobStatus::Failed).await;
                                if let Err(e2) = persistence
                                    .update_job_status(
                                        &job.id,
                                        "failed",
                                        None,
                                        Some(&e.to_string()),
                                    )
                                    .await
                                {
                                    tracing::error!("Failed to persist failure: {}", e2);
                                }
                                let _ = persistence
                                    .add_log(
                                        &job.id,
                                        "error",
                                        &format!("Job failed after {} retries: {}", new_retry, e),
                                        None,
                                    )
                                    .await;
                            }
                        }
                    }
                } else {
                    // No jobs available, wait before checking again
                    sleep(Duration::from_millis(200)).await;
                }
            }
        });
    }

    /// Execute a specific job type
    async fn execute_job(job: &JobInfo, _persistence: &BatchPersistence) -> AppResult<()> {
        // Record start time
        let _start = std::time::Instant::now();

        // Log job start
        let _ = _persistence
            .add_log(
                &job.id,
                "info",
                &format!("Starting {} job", job.job_type.as_str()),
                None,
            )
            .await;

        // TODO: In a full implementation, this would dispatch to the actual service
        // For now, simulate processing with a progress update pattern
        //
        // match job.job_type {
        //     JobType::Ocr => { ocr_service.run_batch(comic_id, pages) }
        //     JobType::BubbleDetection => { bubble_service.detect_bubbles_batch(comic_id, pages) }
        //     etc.
        // }

        tracing::info!(
            "Executing job {}: {} (comic={:?}, pages={:?}-{:?})",
            job.id,
            job.job_type.as_str(),
            job.comic_id,
            job.page_start,
            job.page_end,
        );

        // Simulate processing delay for demonstration
        // In production, this would call the actual service
        tokio::time::sleep(Duration::from_millis(100)).await;

        Ok(())
    }

    /// Check if worker is running
    pub async fn is_running(&self) -> bool {
        *self.running.lock().await
    }
}
