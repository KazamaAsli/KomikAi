use serde::{Deserialize, Serialize};

use crate::image_processing::config::InpaintingBackend;
use crate::image_processing::{ImageProcessingStats, ProcessingDebugData};

/// Debug visualization mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DebugViewMode {
    /// Show original unprocessed image
    Original,
    /// Show generated mask
    Mask,
    /// Show inpainted result
    Inpaint,
    /// Show processed image with overlay
    Overlay,
    /// Show side-by-side comparison
    SideBySide,
}

impl Default for DebugViewMode {
    fn default() -> Self {
        Self::Original
    }
}

/// Debug information for image processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageProcessingDebugInfo {
    pub view_mode: DebugViewMode,
    pub stats: ImageProcessingStats,
    pub debug_data: Option<ProcessingDebugData>,
    pub backend: InpaintingBackend,
    pub processing_time_ms: f64,
}

/// Generate debug info for a processing run
pub fn generate_processing_debug(
    stats: &ImageProcessingStats,
    debug_data: Option<ProcessingDebugData>,
    backend: InpaintingBackend,
) -> ImageProcessingDebugInfo {
    ImageProcessingDebugInfo {
        view_mode: DebugViewMode::Original,
        stats: stats.clone(),
        debug_data,
        backend,
        processing_time_ms: stats.total_processing_time_ms,
    }
}
