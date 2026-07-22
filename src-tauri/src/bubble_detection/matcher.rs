use serde::{Deserialize, Serialize};

use super::detector::BubbleCandidate;
use crate::ocr::backend::OcrBlock;

/// A matched pair of bubble + OCR block
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BubbleTextMatch {
    /// Reference to bubble index
    pub bubble_index: u32,
    /// Index of the primary OCR block in this bubble
    pub ocr_block_index: u32,
    /// IoU score between bubble and OCR block
    pub iou: f64,
    /// Distance between centroids (normalized 0.0–1.0)
    pub centroid_distance: f64,
    /// How much the OCR block overlaps the bubble (0.0–1.0)
    pub overlap_fraction: f64,
    /// Merged text from all matched OCR blocks in this bubble
    pub merged_text: String,
    /// All OCR block indices matched to this bubble
    pub matched_block_indices: Vec<u32>,
    /// Overall matching confidence
    pub confidence: f64,
}

/// Configuration for bubble-OCR matching
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatcherConfig {
    /// Minimum IoU to consider a match
    pub min_iou: f64,
    /// Maximum centroid distance for matching (fraction of page)
    pub max_centroid_distance: f64,
    /// Minimum overlap fraction
    pub min_overlap: f64,
    /// Weight for IoU in confidence calculation
    pub iou_weight: f64,
    /// Weight for overlap in confidence calculation
    pub overlap_weight: f64,
    /// Weight for inverse centroid distance in confidence
    pub distance_weight: f64,
}

impl Default for MatcherConfig {
    fn default() -> Self {
        Self {
            min_iou: 0.05,
            max_centroid_distance: 0.3,
            min_overlap: 0.1,
            iou_weight: 0.5,
            overlap_weight: 0.3,
            distance_weight: 0.2,
        }
    }
}

/// Matcher links detected bubbles with OCR text blocks.
///
/// Matching strategy:
/// 1. For each bubble, find OCR blocks whose centroids are within the bubble
/// 2. Compute IoU between bubble bbox and OCR block bbox
/// 3. Compute centroid distance
/// 4. Score and threshold matches
/// 5. Merge multiple OCR blocks in same bubble
pub struct BubbleMatcher {
    config: MatcherConfig,
}

impl BubbleMatcher {
    pub fn new(config: MatcherConfig) -> Self {
        Self { config }
    }

    /// Match bubbles with OCR blocks.
    /// Returns a list of matches (one per bubble that has at least one matching OCR block).
    pub fn match_bubbles(
        &self,
        bubbles: &[BubbleCandidate],
        ocr_blocks: &[OcrBlock],
    ) -> Vec<BubbleTextMatch> {
        if bubbles.is_empty() || ocr_blocks.is_empty() {
            return vec![];
        }

        let mut matches: Vec<BubbleTextMatch> = Vec::new();

        for bubble in bubbles {
            // Find all OCR blocks that could belong to this bubble
            let mut matched_indices: Vec<(u32, f64, f64, f64)> = Vec::new(); // (block_idx, iou, centroid_dist, overlap)

            for (block_idx, block) in ocr_blocks.iter().enumerate() {
                let (iou, centroid_dist, overlap) = self.compute_match_scores(bubble, block);

                if iou >= self.config.min_iou
                    && centroid_dist <= self.config.max_centroid_distance
                    && overlap >= self.config.min_overlap
                {
                    matched_indices.push((block_idx as u32, iou, centroid_dist, overlap));
                }
            }

            if matched_indices.is_empty() {
                continue;
            }

            // Sort by IoU descending
            matched_indices
                .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

            // Take the best match as primary
            let (primary_idx, best_iou, best_dist, best_overlap) = matched_indices[0];

            // Calculate confidence
            let norm_dist = 1.0 - (best_dist / self.config.max_centroid_distance).min(1.0);
            let confidence = best_iou * self.config.iou_weight
                + best_overlap * self.config.overlap_weight
                + norm_dist * self.config.distance_weight;

            // Merge text from all matched blocks
            let mut merged_text = String::new();
            let all_indices: Vec<u32> = matched_indices.iter().map(|m| m.0).collect();

            for &idx in &all_indices {
                if let Some(block) = ocr_blocks.get(idx as usize) {
                    if !merged_text.is_empty() {
                        merged_text.push(' ');
                    }
                    merged_text.push_str(&block.text);
                }
            }

            matches.push(BubbleTextMatch {
                bubble_index: bubble.bubble_index,
                ocr_block_index: primary_idx,
                iou: best_iou,
                centroid_distance: best_dist,
                overlap_fraction: best_overlap,
                merged_text,
                matched_block_indices: all_indices,
                confidence,
            });
        }

        // Sort by confidence descending
        matches.sort_by(|a, b| {
            b.confidence
                .partial_cmp(&a.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        matches
    }

    /// Compute matching scores between a bubble and an OCR block.
    fn compute_match_scores(&self, bubble: &BubbleCandidate, block: &OcrBlock) -> (f64, f64, f64) {
        // Bubble bbox in normalized coordinates
        let [bx, by, bw, bh] = bubble.bbox;

        // OCR block bbox (these are also normalized 0.0–1.0 from OCR coordinates)
        let obx = block.bbox_x;
        let oby = block.bbox_y;
        let obw = block.bbox_width;
        let obh = block.bbox_height;

        // Compute IoU
        let iou = Self::compute_iou(bx, by, bw, bh, obx, oby, obw, obh);

        // Compute centroid distance
        let bcx = bx + bw / 2.0;
        let bcy = by + bh / 2.0;
        let ocx = obx + obw / 2.0;
        let ocy = oby + obh / 2.0;
        let centroid_dist = (((bcx - ocx).powi(2) + (bcy - ocy).powi(2)).sqrt()).min(1.0); // Normalize to max 1.0

        // Compute overlap fraction (how much of OCR block is inside bubble)
        let overlap = BubbleMatcher::compute_overlap_fraction(bx, by, bw, bh, obx, oby, obw, obh);

        (iou, centroid_dist, overlap)
    }

    /// Compute Intersection over Union of two bounding boxes.
    fn compute_iou(ax: f64, ay: f64, aw: f64, ah: f64, bx: f64, by: f64, bw: f64, bh: f64) -> f64 {
        let ix = ax.max(bx);
        let iy = ay.max(by);
        let iw = (ax + aw).min(bx + bw) - ix;
        let ih = (ay + ah).min(by + bh) - iy;

        if iw <= 0.0 || ih <= 0.0 {
            return 0.0;
        }

        let intersection = iw * ih;
        let union = aw * ah + bw * bh - intersection;

        if union <= 0.0 {
            0.0
        } else {
            intersection / union
        }
    }

    /// Compute how much of the OCR block overlaps with the bubble (fraction 0.0–1.0).
    fn compute_overlap_fraction(
        ax: f64,
        ay: f64,
        aw: f64,
        ah: f64,
        bx: f64,
        by: f64,
        bw: f64,
        bh: f64,
    ) -> f64 {
        let ix = ax.max(bx);
        let iy = ay.max(by);
        let iw = (ax + aw).min(bx + bw) - ix;
        let ih = (ay + ah).min(by + bh) - iy;

        if iw <= 0.0 || ih <= 0.0 {
            return 0.0;
        }

        let overlap_area = iw * ih;
        let block_area = bw * bh;

        if block_area <= 0.0 {
            0.0
        } else {
            overlap_area / block_area
        }
    }

    /// Get reference to configuration
    pub fn config(&self) -> &MatcherConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ocr::backend::OcrBlock;

    fn make_bubble(index: u32, bx: f64, by: f64, bw: f64, bh: f64) -> BubbleCandidate {
        BubbleCandidate {
            bubble_index: index,
            bubble_type: crate::bubble_detection::detector::BubbleType::Speech,
            bbox: [bx, by, bw, bh],
            center: [bx + bw / 2.0, by + bh / 2.0],
            area_fraction: bw * bh,
            contour: vec![],
            confidence: 0.8,
            aspect_ratio: bw / bh,
            roundness: 0.6,
        }
    }

    fn make_ocr_block(index: u32, bx: f64, by: f64, bw: f64, bh: f64, text: &str) -> OcrBlock {
        OcrBlock {
            block_index: index,
            text: text.to_string(),
            confidence: 0.9,
            bbox_x: bx,
            bbox_y: by,
            bbox_width: bw,
            bbox_height: bh,
            rotation: 0.0,
            language: Some("ja".to_string()),
        }
    }

    #[test]
    fn test_iou_perfect_overlap() {
        let iou = BubbleMatcher::compute_iou(0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0);
        assert!((iou - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_iou_no_overlap() {
        let iou = BubbleMatcher::compute_iou(0.0, 0.0, 0.1, 0.1, 0.9, 0.9, 0.1, 0.1);
        assert!((iou - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_iou_partial() {
        let iou = BubbleMatcher::compute_iou(0.0, 0.0, 0.5, 0.5, 0.25, 0.25, 0.5, 0.5);
        // Intersection: (0.25,0.25,0.25,0.25) area = 0.0625
        // Union: 0.25 + 0.25 - 0.0625 = 0.4375
        // IoU: 0.0625/0.4375 ≈ 0.143
        assert!((iou - 0.143).abs() < 0.01);
    }

    #[test]
    fn test_match_bubbles_basic() {
        let matcher = BubbleMatcher::default();
        let bubbles = vec![make_bubble(0, 0.1, 0.1, 0.3, 0.2)];
        let blocks = vec![make_ocr_block(0, 0.12, 0.12, 0.2, 0.1, "Hello")];

        let matches = matcher.match_bubbles(&bubbles, &blocks);
        assert_eq!(matches.len(), 1);
        assert!(matches[0].iou > 0.0);
        assert_eq!(matches[0].merged_text, "Hello");
    }

    #[test]
    fn test_match_no_blocks() {
        let matcher = BubbleMatcher::default();
        let bubbles = vec![make_bubble(0, 0.1, 0.1, 0.3, 0.2)];
        let matches = matcher.match_bubbles(&bubbles, &[]);
        assert!(matches.is_empty());
    }

    #[test]
    fn test_overlap_fraction() {
        let overlap =
            BubbleMatcher::compute_overlap_fraction(0.0, 0.0, 1.0, 1.0, 0.25, 0.25, 0.5, 0.5);
        // Overlap area = 0.25, OCR block area = 0.25
        assert!((overlap - 1.0).abs() < 0.001);
    }
}

impl Default for BubbleMatcher {
    fn default() -> Self {
        Self::new(MatcherConfig::default())
    }
}
