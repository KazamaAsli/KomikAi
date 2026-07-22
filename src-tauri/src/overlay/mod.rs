pub mod cache;
pub mod config;
pub mod debug;
pub mod font;
pub mod layout;
pub mod positioning;
pub mod renderer;
pub mod style;

pub use cache::*;
pub use config::*;
pub use debug::*;
pub use font::*;
pub use layout::*;
pub use positioning::*;
pub use renderer::*;
pub use style::*;

use serde::{Deserialize, Serialize};

/// A single overlay region to be rendered on a comic page
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayRegion {
    /// Unique identifier for this region
    pub region_id: i64,
    /// Index within the page
    pub region_index: u32,
    /// Bubble type: speech, thought, caption, narration, unknown
    pub bubble_type: String,
    /// Bounding box relative to the page (normalized 0.0 - 1.0 or pixel)
    pub bbox_x: f64,
    pub bbox_y: f64,
    pub bbox_width: f64,
    pub bbox_height: f64,
    /// Rotation angle in degrees
    pub rotation: f64,
    /// Original (OCR) text
    pub original_text: String,
    /// Translated text
    pub translated_text: String,
    /// OCR confidence
    pub ocr_confidence: Option<f64>,
    /// Translation confidence
    pub translation_confidence: Option<f64>,
    /// Whether the translation has been verified
    pub is_verified: bool,
    /// Computed layout information (populated by layout engine)
    pub layout: Option<TextLayoutInfo>,
}

/// Layout information for text rendering within a bubble
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextLayoutInfo {
    /// Computed font size in pixels
    pub font_size: f64,
    /// Number of text lines after wrapping
    pub line_count: u32,
    /// Individual line texts
    pub lines: Vec<String>,
    /// Whether text overflows the bubble
    pub overflow: bool,
    /// Scale factor applied (1.0 = no scaling)
    pub scale_factor: f64,
    /// Actual rendered width in pixels
    pub render_width: f64,
    /// Actual rendered height in pixels
    pub render_height: f64,
}

/// Complete overlay data for a single page
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageOverlayData {
    pub page_id: i64,
    pub page_width: i64,
    pub page_height: i64,
    pub regions: Vec<OverlayRegion>,
    pub display_mode: DisplayMode,
}

/// Overlay data request parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayDataRequest {
    pub page_id: i64,
    pub page_width: i64,
    pub page_height: i64,
    pub display_mode: Option<DisplayMode>,
}

/// Statistics for overlay rendering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayRenderStats {
    pub total_regions: usize,
    pub rendered_regions: usize,
    pub layout_time_ms: f64,
    pub total_processing_time_ms: f64,
    pub cache_hit: bool,
    pub memory_estimate_bytes: u64,
}
