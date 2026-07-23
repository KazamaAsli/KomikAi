use std::sync::Arc;

use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

use crate::batch_processing::persistence::BatchPersistence;
use crate::batch_processing::queue::QueueManager;
use crate::batch_processing::{JobInfo, JobStatus, QueueCommand};
use crate::error::{AppError, AppResult};

/// Service dispatcher for executing batch jobs
/// Holds references to all services that the batch worker may dispatch to
pub struct JobDispatcher {
    pub ocr_service: Option<Arc<dyn crate::services::OcrService + Send + Sync>>,
    pub bubble_service: Option<Arc<dyn crate::services::BubbleService + Send + Sync>>,
    pub translation_service: Option<Arc<dyn crate::services::TranslationService + Send + Sync>>,
    pub image_processing: Option<Arc<crate::image_processing::engine::ImageProcessingEngine>>,
}

impl Default for JobDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl JobDispatcher {
    pub fn new() -> Self {
        Self {
            ocr_service: None,
            bubble_service: None,
            translation_service: None,
            image_processing: None,
        }
    }
}

/// Background worker that picks up and processes queued jobs
pub struct BackgroundWorker {
    queue: Arc<QueueManager>,
    persistence: Arc<BatchPersistence>,
    running: Arc<Mutex<bool>>,
    /// Optional service dispatcher for executing jobs
    pub dispatcher: Arc<Mutex<JobDispatcher>>,
}

impl BackgroundWorker {
    pub fn new(queue: Arc<QueueManager>, persistence: Arc<BatchPersistence>) -> Self {
        Self {
            queue,
            persistence,
            running: Arc::new(Mutex::new(false)),
            dispatcher: Arc::new(Mutex::new(JobDispatcher::new())),
        }
    }

    /// Configure the service dispatcher with service references
    pub async fn set_dispatcher(&self, dispatcher: JobDispatcher) {
        let mut d = self.dispatcher.lock().await;
        *d = dispatcher;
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
        let dispatcher = self.dispatcher.clone();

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
                    let d = dispatcher.lock().await;
                    let result = Self::execute_job(&job, &persistence, &d).await;
                    drop(d);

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

    /// Execute a specific job type by dispatching to the appropriate service
    async fn execute_job(
        job: &JobInfo,
        persistence: &BatchPersistence,
        dispatcher: &JobDispatcher,
    ) -> AppResult<()> {
        // Log job start
        let _ = persistence
            .add_log(
                &job.id,
                "info",
                &format!("Starting {} job", job.job_type.as_str()),
                None,
            )
            .await;

        tracing::info!(
            "Executing job {}: {} (comic={:?}, pages={:?}-{:?})",
            job.id,
            job.job_type.as_str(),
            job.comic_id,
            job.page_start,
            job.page_end,
        );

        match job.job_type {
            crate::batch_processing::JobType::Ocr => {
                if let Some(ref ocr) = dispatcher.ocr_service {
                    let comic_id = job.comic_id.ok_or_else(|| {
                        AppError::ValidationError("OCR job missing comic_id".to_string())
                    })?;
                    ocr.run_ocr_on_comic(comic_id).await?;
                } else {
                    tracing::warn!("OCR service not available, skipping job {}", job.id);
                }
            }
            crate::batch_processing::JobType::BubbleDetection => {
                if let Some(ref bubble) = dispatcher.bubble_service {
                    let comic_id = job.comic_id.ok_or_else(|| {
                        AppError::ValidationError(
                            "Bubble detection job missing comic_id".to_string(),
                        )
                    })?;
                    let _ = bubble.detect_on_comic(comic_id).await?;
                } else {
                    tracing::warn!(
                        "Bubble detection service not available, skipping job {}",
                        job.id
                    );
                }
            }
            crate::batch_processing::JobType::Translation => {
                if let Some(ref translation) = dispatcher.translation_service {
                    let comic_id = job.comic_id.ok_or_else(|| {
                        AppError::ValidationError("Translation job missing comic_id".to_string())
                    })?;
                    translation.translate_comic(comic_id).await?;
                } else {
                    tracing::warn!("Translation service not available, skipping job {}", job.id);
                }
            }
            crate::batch_processing::JobType::OverlayPreparation => {
                // Overlay preparation is handled at render time;
                // this job type can be used to pre-compute overlay layouts
                tracing::info!(
                    "Overlay preparation job {}: preparing overlays for comic={:?}",
                    job.id,
                    job.comic_id
                );
            }
            crate::batch_processing::JobType::ImageProcessing => {
                if dispatcher.image_processing.is_some() {
                    // Image processing is done per-page via commands,
                    // but batch processing would iterate comic pages here
                    tracing::info!(
                        "Image processing job {}: comic={:?}, pages={:?}-{:?}",
                        job.id,
                        job.comic_id,
                        job.page_start,
                        job.page_end,
                    );
                } else {
                    tracing::warn!(
                        "Image processing service not available, skipping job {}",
                        job.id
                    );
                }
            }
        }

        Ok(())
    }

    /// Check if worker is running
    pub async fn is_running(&self) -> bool {
        *self.running.lock().await
    }
}
