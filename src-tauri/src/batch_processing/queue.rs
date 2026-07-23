use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tokio::sync::{mpsc, Mutex};

use crate::batch_processing::{JobInfo, JobStatus, QueueInfo};

/// Command sent to the queue manager
pub enum QueueCommand {
    Start,
    Pause,
    Resume,
    Cancel { job_id: String },
    RetryFailed { job_id: String },
    ClearFinished,
    Shutdown,
}

/// Queue manager for scheduling and controlling batch jobs
pub struct QueueManager {
    /// All jobs indexed by ID
    jobs: Arc<Mutex<HashMap<String, JobInfo>>>,
    /// Whether the queue is paused
    paused: Arc<AtomicBool>,
    /// Whether the queue is shutting down
    shutting_down: Arc<AtomicBool>,
    /// Channel for sending commands to the queue
    command_tx: mpsc::UnboundedSender<QueueCommand>,
    /// Channel for receiving commands (pub(crate) for worker access)
    pub(crate) command_rx: Arc<Mutex<mpsc::UnboundedReceiver<QueueCommand>>>,
}

impl Default for QueueManager {
    fn default() -> Self {
        Self::new()
    }
}

impl QueueManager {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        Self {
            jobs: Arc::new(Mutex::new(HashMap::new())),
            paused: Arc::new(AtomicBool::new(false)),
            shutting_down: Arc::new(AtomicBool::new(false)),
            command_tx: tx,
            command_rx: Arc::new(Mutex::new(rx)),
        }
    }

    /// Get the command sender
    pub fn command_sender(&self) -> mpsc::UnboundedSender<QueueCommand> {
        self.command_tx.clone()
    }

    /// Get paused flag
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    /// Get shutting down flag
    pub fn is_shutting_down(&self) -> bool {
        self.shutting_down.load(Ordering::SeqCst)
    }

    /// Get jobs map
    pub fn jobs(&self) -> Arc<Mutex<HashMap<String, JobInfo>>> {
        self.jobs.clone()
    }

    /// Add a new job to the queue
    pub async fn add_job(&self, job: JobInfo) {
        let mut jobs = self.jobs.lock().await;
        jobs.insert(job.id.clone(), job);
    }

    /// Update a job's status
    pub async fn update_job_status(&self, job_id: &str, status: JobStatus) {
        let mut jobs = self.jobs.lock().await;
        if let Some(job) = jobs.get_mut(job_id) {
            job.status = status;
        }
    }

    /// Update job progress
    pub async fn update_job_progress(
        &self,
        job_id: &str,
        completed: i64,
        failed: i64,
        current: Option<String>,
    ) {
        let mut jobs = self.jobs.lock().await;
        if let Some(job) = jobs.get_mut(job_id) {
            job.completed_items = completed;
            job.failed_items = failed;
            job.current_item = current;
        }
    }

    /// Get a job by ID
    pub async fn get_job(&self, job_id: &str) -> Option<JobInfo> {
        let jobs = self.jobs.lock().await;
        jobs.get(job_id).cloned()
    }

    /// Get queue summary
    pub async fn get_queue_info(&self) -> QueueInfo {
        let jobs = self.jobs.lock().await;
        let total = jobs.len() as i64;
        let mut queued = 0i64;
        let mut running = 0i64;
        let mut completed = 0i64;
        let mut failed = 0i64;
        let mut cancelled = 0i64;
        let mut paused = 0i64;
        let mut total_duration = 0.0;
        let mut duration_count = 0i64;

        for job in jobs.values() {
            match job.status {
                JobStatus::Queued => queued += 1,
                JobStatus::Running => running += 1,
                JobStatus::Completed => {
                    completed += 1;
                    if let Some(d) = job.duration_secs {
                        total_duration += d;
                        duration_count += 1;
                    }
                }
                JobStatus::Failed => failed += 1,
                JobStatus::Cancelled => cancelled += 1,
                JobStatus::Paused => paused += 1,
            }
        }

        let avg_duration = if duration_count > 0 {
            Some(total_duration / duration_count as f64)
        } else {
            None
        };

        QueueInfo {
            total_jobs: total,
            queued_jobs: queued,
            running_jobs: running,
            completed_jobs: completed,
            failed_jobs: failed,
            cancelled_jobs: cancelled,
            paused_jobs: paused,
            average_duration_secs: avg_duration,
        }
    }

    /// Get next queued job
    pub async fn next_queued_job(&self) -> Option<JobInfo> {
        let jobs = self.jobs.lock().await;
        let mut candidates: Vec<&JobInfo> = jobs
            .values()
            .filter(|j| j.status == JobStatus::Queued)
            .collect();
        candidates.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then(a.created_at.cmp(&b.created_at))
        });
        candidates.first().map(|j| (*j).clone())
    }

    /// Process a queue command
    pub async fn process_command(&self, cmd: QueueCommand) {
        match cmd {
            QueueCommand::Start => {
                self.paused.store(false, Ordering::SeqCst);
            }
            QueueCommand::Pause => {
                self.paused.store(true, Ordering::SeqCst);
                let mut jobs = self.jobs.lock().await;
                for job in jobs.values_mut() {
                    if job.status == JobStatus::Running {
                        job.status = JobStatus::Paused;
                    }
                }
            }
            QueueCommand::Resume => {
                self.paused.store(false, Ordering::SeqCst);
            }
            QueueCommand::Cancel { job_id } => {
                let mut jobs = self.jobs.lock().await;
                if let Some(job) = jobs.get_mut(&job_id) {
                    if !job.status.is_terminal() {
                        job.status = JobStatus::Cancelled;
                    }
                }
            }
            QueueCommand::RetryFailed { job_id } => {
                let mut jobs = self.jobs.lock().await;
                if let Some(job) = jobs.get_mut(&job_id) {
                    if job.status == JobStatus::Failed {
                        job.status = JobStatus::Queued;
                        job.retry_count = 0;
                        job.completed_items = 0;
                        job.failed_items = 0;
                        job.error_message = None;
                    }
                }
            }
            QueueCommand::ClearFinished => {
                let mut jobs = self.jobs.lock().await;
                jobs.retain(|_, job| !job.status.is_terminal());
            }
            QueueCommand::Shutdown => {
                self.shutting_down.store(true, Ordering::SeqCst);
                self.paused.store(false, Ordering::SeqCst);
            }
        }
    }
}
