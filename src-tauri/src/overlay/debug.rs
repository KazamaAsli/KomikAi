use serde::{Deserialize, Serialize};

use crate::overlay::layout::LayoutResult;
use crate::overlay::OverlayRegion;

/// Debug information for a single overlay region
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugOverlayInfo {
    pub region_id: i64,
    pub region_index: u32,
    pub bubble_type: String,
    pub bbox_x: f64,
    pub bbox_y: f64,
    pub bbox_width: f64,
    pub bbox_height: f64,
    pub original_text: String,
    pub translated_text: String,
    pub ocr_confidence: Option<f64>,
    pub translation_confidence: Option<f64>,
    pub font_size: f64,
    pub line_count: u32,
    pub overflow: bool,
    pub is_verified: bool,
}

/// Complete debug overlay data for a page
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugOverlayData {
    pub regions: Vec<DebugOverlayInfo>,
    pub total_regions: usize,
    pub total_bubbles: usize,
    pub total_matched: usize,
}

impl DebugOverlayInfo {
    /// Create debug info from a region and its layout
    pub fn from_region(region: &OverlayRegion, layout: Option<&LayoutResult>) -> Self {
        Self {
            region_id: region.region_id,
            region_index: region.region_index,
            bubble_type: region.bubble_type.clone(),
            bbox_x: region.bbox_x,
            bbox_y: region.bbox_y,
            bbox_width: region.bbox_width,
            bbox_height: region.bbox_height,
            original_text: region.original_text.clone(),
            translated_text: region.translated_text.clone(),
            ocr_confidence: region.ocr_confidence,
            translation_confidence: region.translation_confidence,
            font_size: layout.map(|l| l.font_size).unwrap_or(0.0),
            line_count: layout.map(|l| l.line_count).unwrap_or(0),
            overflow: layout.map(|l| l.overflow).unwrap_or(false),
            is_verified: region.is_verified,
        }
    }
}

/// Debug overlay renderer
#[derive(Debug, Default)]
pub struct DebugOverlayRenderer;

impl DebugOverlayRenderer {
    /// Generate debug info for all regions
    pub fn generate_debug_data(
        regions: &[OverlayRegion],
        layouts: &[Option<LayoutResult>],
    ) -> DebugOverlayData {
        let debug_regions: Vec<DebugOverlayInfo> = regions
            .iter()
            .zip(layouts.iter())
            .map(|(region, layout)| DebugOverlayInfo::from_region(region, layout.as_ref()))
            .collect();

        let total_bubbles = regions.len();
        let total_matched = regions
            .iter()
            .filter(|r| !r.translated_text.is_empty())
            .count();

        DebugOverlayData {
            total_regions: debug_regions.len(),
            total_bubbles,
            total_matched,
            regions: debug_regions,
        }
    }

    /// Generate CSS overlay string for debug visualization
    pub fn generate_debug_css(&self, info: &DebugOverlayInfo) -> String {
        format!(
            r#"
            /* Debug overlay for region {} */
            position: absolute;
            left: {:.1}px;
            top: {:.1}px;
            width: {:.1}px;
            height: {:.1}px;
            border: 2px dashed rgba(255, 0, 0, 0.8);
            background: rgba(255, 0, 0, 0.05);
            pointer-events: none;
            z-index: 999;
            "#,
            info.region_id, info.bbox_x, info.bbox_y, info.bbox_width, info.bbox_height,
        )
    }

    /// Generate debug label HTML
    pub fn generate_debug_label(&self, info: &DebugOverlayInfo) -> String {
        format!(
            "<div style=\"font-size:10px;color:#fff;background:rgba(0,0,0,0.8);padding:2px 4px;\
             border-radius:2px;position:absolute;top:-20px;left:0;white-space:nowrap;\
             font-family:monospace;\">\
             ID:{} | {} | OCR:{:.0}% | TR:{:.0}% | Font:{:.0}px | {} | {} \
             </div>",
            info.region_id,
            info.bubble_type,
            info.ocr_confidence.unwrap_or(0.0) * 100.0,
            info.translation_confidence.unwrap_or(0.0) * 100.0,
            info.font_size,
            if info.overflow { "⚠OVERFLOW" } else { "OK" },
            if info.is_verified { "✓VERIFIED" } else { "" },
        )
    }
}
