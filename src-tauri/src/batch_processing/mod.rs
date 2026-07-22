pub mod logging;
pub mod persistence;
pub mod queue;
pub mod worker;

pub use logging::*;
pub use persistence::*;
pub use queue::*;
pub use worker::*;

use serde::{Deserialize, Serialize};

/// Type of batch job
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobType {
    Ocr,
    BubbleDetection,
    Translation,
    OverlayPreparation,
    ImageProcessing,
}

impl JobType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ocr => "ocr",
            Self::BubbleDetection => "bubble_detection",
            Self::Translation => "translation",
            Self::OverlayPreparation => "overlay_preparation",
            Self::ImageProcessing => "image_processing",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "ocr" => Some(Self::Ocr),
            "bubble_detection" => Some(Self::BubbleDetection),
            "translation" => Some(Self::Translation),
            "overlay_preparation" => Some(Self::OverlayPreparation),
            "image_processing" => Some(Self::ImageProcessing),
            _ => None,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Ocr => "OCR",
            Self::BubbleDetection => "Bubble Detection",
            Self::Translation => "Translation",
            Self::OverlayPreparation => "Overlay Prep",
            Self::ImageProcessing => "Image Processing",
        }
    }
}

/// Status of a batch job
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobStatus {
    Queued,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "queued" => Some(Self::Queued),
            "running" => Some(Self::Running),
            "paused" => Some(Self::Paused),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// A single batch job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobInfo {
    pub id: String,
    pub job_type: JobType,
    pub status: JobStatus,
    pub priority: i32,
    pub retry_count: i32,
    pub max_retries: i32,

    pub comic_id: Option<i64>,
    pub page_start: Option<i32>,
    pub page_end: Option<i32>,

    pub total_items: i64,
    pub completed_items: i64,
    pub failed_items: i64,
    pub current_item: Option<String>,

    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub duration_secs: Option<f64>,

    pub error_message: Option<String>,
    pub config_json: Option<String>,
}

impl JobInfo {
    pub fn progress(&self) -> f64 {
        if self.total_items == 0 {
            return 0.0;
        }
        let done = self.completed_items + self.failed_items;
        (done as f64 / self.total_items as f64) * 100.0
    }

    pub fn eta(&self) -> Option<f64> {
        if self.total_items == 0 || self.completed_items == 0 {
            return None;
        }
        // ETA = (total - completed) * (elapsed / completed)
        if let Some(duration) = self.duration_secs {
            let rate = self.completed_items as f64 / duration;
            if rate > 0.0 {
                let remaining = (self.total_items - self.completed_items) as f64;
                return Some(remaining / rate);
            }
        }
        None
    }
}

/// Queue summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueInfo {
    pub total_jobs: i64,
    pub queued_jobs: i64,
    pub running_jobs: i64,
    pub completed_jobs: i64,
    pub failed_jobs: i64,
    pub cancelled_jobs: i64,
    pub paused_jobs: i64,
    pub average_duration_secs: Option<f64>,
}
