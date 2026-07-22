use serde::Serialize;

use super::detector::{BubbleCandidate, BubbleType};
use super::matcher::BubbleTextMatch;

/// Debug information for a single bubble detection result
#[derive(Debug, Clone, Serialize)]
pub struct BubbleDebugInfo {
    /// Page ID
    pub page_id: i64,
    /// Total bubbles detected
    pub total_bubbles: usize,
    /// Bubbles with matching OCR text
    pub matched_bubbles: usize,
    /// Processing time in ms
    pub processing_time_ms: u64,
    /// Detection configuration used
    pub threshold: u8,
    pub min_area: f64,
    pub min_roundness: f64,
    /// Per-bubble debug outlines
    pub bubble_outlines: Vec<BubbleDebugOutline>,
}

/// Debug outline for a single bubble
#[derive(Debug, Clone, Serialize)]
pub struct BubbleDebugOutline {
    /// Bubble index
    pub index: u32,
    /// Bubble type label
    pub type_label: String,
    /// Contour polygon points normalized 0.0–1.0
    pub contour: Vec<[f64; 2]>,
    /// Bounding box [x, y, w, h]
    pub bbox: [f64; 4],
    /// Center point
    pub center: [f64; 2],
    /// Confidence
    pub confidence: f64,
    /// Matched text (if any)
    pub matched_text: Option<String>,
    /// Color for display (hex, different per type)
    pub display_color: String,
    /// Whether this bubble is highlighted (e.g., currently selected)
    pub highlighted: bool,
}

/// Get a display color for a bubble type
pub fn bubble_type_color(bubble_type: BubbleType) -> String {
    match bubble_type {
        BubbleType::Speech => "#3B82F6".to_string(),    // Blue
        BubbleType::Thought => "#8B5CF6".to_string(),   // Purple
        BubbleType::Caption => "#F59E0B".to_string(),   // Amber
        BubbleType::Narration => "#10B981".to_string(), // Emerald
        BubbleType::Unknown => "#6B7280".to_string(),   // Gray
    }
}

/// Build debug outlines from bubble detection results
pub fn build_debug_outlines(
    bubbles: &[BubbleCandidate],
    matches: &[BubbleTextMatch],
) -> Vec<BubbleDebugOutline> {
    bubbles
        .iter()
        .map(|bubble| {
            let matched = matches
                .iter()
                .find(|m| m.bubble_index == bubble.bubble_index);
            BubbleDebugOutline {
                index: bubble.bubble_index,
                type_label: format!("{:?}", bubble.bubble_type),
                contour: bubble.contour.clone(),
                bbox: bubble.bbox,
                center: bubble.center,
                confidence: bubble.confidence,
                matched_text: matched.map(|m| m.merged_text.clone()),
                display_color: bubble_type_color(bubble.bubble_type),
                highlighted: false,
            }
        })
        .collect()
}

impl BubbleDebugInfo {
    pub fn new(
        page_id: i64,
        bubbles: &[BubbleCandidate],
        matches: &[BubbleTextMatch],
        processing_time_ms: u64,
        config: &super::detector::DetectionConfig,
    ) -> Self {
        Self {
            page_id,
            total_bubbles: bubbles.len(),
            matched_bubbles: matches.len(),
            processing_time_ms,
            threshold: config.binary_threshold,
            min_area: config.min_area_fraction,
            min_roundness: config.min_roundness,
            bubble_outlines: build_debug_outlines(bubbles, matches),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bubble_type_color() {
        assert_eq!(bubble_type_color(BubbleType::Speech), "#3B82F6");
        assert_eq!(bubble_type_color(BubbleType::Thought), "#8B5CF6");
    }

    #[test]
    fn test_build_debug_outlines_empty() {
        let outlines = build_debug_outlines(&[], &[]);
        assert!(outlines.is_empty());
    }
}
