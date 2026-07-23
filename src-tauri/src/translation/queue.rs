use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

/// Status of a translation job
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum JobStatus {
    Queued,
    Running,
    Paused,
    Completed,
    Cancelled,
    Failed(String),
}

/// A translation job — translates text from one or more pages
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationJob {
    pub id: u64,
    pub comic_id: i64,
    pub page_numbers: Vec<u32>,
    pub source_lang: String,
    pub target_lang: String,
    pub status: JobStatus,
    pub blocks_total: u32,
    pub blocks_completed: u32,
    pub progress_percent: f64,
    pub created_at: String,
    pub completed_at: Option<String>,
}

/// Job queue for managing translation requests
pub struct TranslationQueue {
    jobs: Arc<Mutex<Vec<TranslationJob>>>,
    paused: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
    next_id: Arc<Mutex<u64>>,
}

impl TranslationQueue {
    pub fn new() -> Self {
        Self {
            jobs: Arc::new(Mutex::new(Vec::new())),
            paused: Arc::new(AtomicBool::new(false)),
            cancelled: Arc::new(AtomicBool::new(false)),
            next_id: Arc::new(Mutex::new(1)),
        }
    }

    /// Create a new translation job
    pub async fn create_job(
        &self,
        comic_id: i64,
        page_numbers: Vec<u32>,
        source_lang: String,
        target_lang: String,
        total_blocks: u32,
    ) -> u64 {
        let mut id_lock = self.next_id.lock().await;
        let job_id = *id_lock;
        *id_lock += 1;

        let job = TranslationJob {
            id: job_id,
            comic_id,
            page_numbers,
            source_lang,
            target_lang,
            status: JobStatus::Queued,
            blocks_total: total_blocks,
            blocks_completed: 0,
            progress_percent: 0.0,
            created_at: Self::now_string(),
            completed_at: None,
        };

        let mut jobs = self.jobs.lock().await;
        jobs.push(job);

        job_id
    }

    /// Get all jobs
    pub async fn get_jobs(&self) -> Vec<TranslationJob> {
        self.jobs.lock().await.clone()
    }

    /// Get a specific job
    pub async fn get_job(&self, job_id: u64) -> Option<TranslationJob> {
        let jobs = self.jobs.lock().await;
        jobs.iter().find(|j| j.id == job_id).cloned()
    }

    /// Update job progress
    pub async fn update_progress(&self, job_id: u64, completed: u32, status: JobStatus) {
        let mut jobs = self.jobs.lock().await;
        if let Some(job) = jobs.iter_mut().find(|j| j.id == job_id) {
            job.blocks_completed = completed;
            job.status = status;

            if job.blocks_total > 0 {
                job.progress_percent = (completed as f64 / job.blocks_total as f64) * 100.0;
            }

            if matches!(job.status, JobStatus::Completed | JobStatus::Cancelled) {
                job.completed_at = Some(Self::now_string());
            }
        }
    }

    /// Pause all jobs
    pub fn pause(&self) {
        self.paused.store(true, Ordering::SeqCst);
    }

    /// Resume all jobs
    pub fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
    }

    /// Check if paused
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    /// Cancel all jobs
    pub fn cancel_all(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        self.paused.store(false, Ordering::SeqCst); // Resume so cancel can propagate
    }

    /// Reset cancel flag
    pub fn reset_cancel(&self) {
        self.cancelled.store(false, Ordering::SeqCst);
    }

    /// Check if cancelled
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// Wait while paused (returns true if cancelled during wait)
    pub async fn wait_if_paused(&self) -> bool {
        while self.is_paused() && !self.is_cancelled() {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        self.is_cancelled()
    }

    /// Generate a consistent epoch-seconds timestamp string
    fn now_string() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        format!("{}", now.as_secs())
    }
}

impl Default for TranslationQueue {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_job() {
        let queue = TranslationQueue::new();
        let id = queue
            .create_job(1, vec![1, 2], "ja".to_string(), "en".to_string(), 10)
            .await;
        assert_eq!(id, 1);
        assert!(queue.get_job(id).await.is_some());
    }

    #[tokio::test]
    async fn test_update_progress() {
        let queue = TranslationQueue::new();
        let id = queue
            .create_job(1, vec![1], "ja".to_string(), "en".to_string(), 10)
            .await;
        queue.update_progress(id, 5, JobStatus::Running).await;

        let job = queue.get_job(id).await.unwrap();
        assert_eq!(job.blocks_completed, 5);
        assert!((job.progress_percent - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_pause_resume() {
        let queue = TranslationQueue::new();
        assert!(!queue.is_paused());
        queue.pause();
        assert!(queue.is_paused());
        queue.resume();
        assert!(!queue.is_paused());
    }

    #[test]
    fn test_cancel() {
        let queue = TranslationQueue::new();
        assert!(!queue.is_cancelled());
        queue.cancel_all();
        assert!(queue.is_cancelled());
        queue.reset_cancel();
        assert!(!queue.is_cancelled());
    }
}
