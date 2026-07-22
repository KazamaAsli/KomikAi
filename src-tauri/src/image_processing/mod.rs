pub mod blending;
pub mod cache;
pub mod config;
pub mod debug;
pub mod engine;
pub mod inpainting;
pub mod mask_generator;
pub mod preprocessing;

pub use blending::*;
pub use cache::*;
pub use config::*;
pub use debug::*;
pub use engine::*;
pub use inpainting::*;
pub use mask_generator::*;
pub use preprocessing::*;

use serde::{Deserialize, Serialize};

/// Display mode for comic page rendering
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageDisplayMode {
    /// Original comic page without any modifications
    Original,
    /// Translated text overlay on original page
    Overlay,
    /// Cleaned bubble (text removed) without overlay
    CleanBubble,
    /// Cleaned bubble with translation overlay
    CleanBubbleWithOverlay,
}

impl Default for PageDisplayMode {
    fn default() -> Self {
        Self::Original
    }
}

impl PageDisplayMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Overlay => "overlay",
            Self::CleanBubble => "clean_bubble",
            Self::CleanBubbleWithOverlay => "clean_bubble_overlay",
        }
    }

    pub fn from_str_value(s: &str) -> Self {
        match s {
            "original" => Self::Original,
            "overlay" => Self::Overlay,
            "clean_bubble" => Self::CleanBubble,
            "clean_bubble_overlay" => Self::CleanBubbleWithOverlay,
            _ => Self::default(),
        }
    }
}

/// Statistics for image processing operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageProcessingStats {
    pub mask_generation_time_ms: f64,
    pub inpainting_time_ms: f64,
    pub blending_time_ms: f64,
    pub total_processing_time_ms: f64,
    pub cache_hit: bool,
    pub memory_estimate_bytes: u64,
    pub backend_used: String,
}

impl Default for ImageProcessingStats {
    fn default() -> Self {
        Self {
            mask_generation_time_ms: 0.0,
            inpainting_time_ms: 0.0,
            blending_time_ms: 0.0,
            total_processing_time_ms: 0.0,
            cache_hit: false,
            memory_estimate_bytes: 0,
            backend_used: "none".to_string(),
        }
    }
}

/// Combined processing result for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageProcessingResult {
    /// Whether processing was successful
    pub success: bool,
    /// Processing statistics
    pub stats: ImageProcessingStats,
    /// Error message if any
    pub error: Option<String>,
    /// Debug data if in debug mode
    pub debug_data: Option<ProcessingDebugData>,
    /// Path to the processed image file (if applicable)
    pub processed_image_path: Option<String>,
}

/// Debug data for image processing visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingDebugData {
    pub original_width: u32,
    pub original_height: u32,
    pub mask_area_percentage: f64,
    pub num_regions: usize,
    pub bounding_boxes: Vec<BoundingBoxDebug>,
}

/// Bounding box debug info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBoxDebug {
    pub region_id: i64,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Page hash used for cache key generation
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct PageProcessingHash {
    pub page_hash: String,
    pub ocr_hash: Option<String>,
    pub bubble_hash: Option<String>,
    pub config_hash: String,
}

/// Processed page image stored in cache
#[derive(Debug, Clone)]
pub struct ProcessedPage {
    pub image_data: Vec<u8>,
    pub format: String,
    pub stats: ImageProcessingStats,
}
