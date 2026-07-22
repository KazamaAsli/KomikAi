use serde::{Deserialize, Serialize};

use super::detector::{BubbleCandidate, BubbleType};

/// Configuration for bubble type classification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzerConfig {
    /// Thought bubbles typically have higher roundness
    pub thought_roundness_min: f64,
    /// Caption boxes are typically rectangular
    pub caption_aspect_ratio_min: f64,
    pub caption_aspect_ratio_max: f64,
    /// Narration boxes are often at page edges
    pub narration_edge_margin: f64,
    /// Minimum confidence to assign a type
    pub min_confidence: f64,
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            thought_roundness_min: 0.7,
            caption_aspect_ratio_min: 1.2,
            caption_aspect_ratio_max: 5.0,
            narration_edge_margin: 0.05,
            min_confidence: 0.3,
        }
    }
}

/// Analyzer classifies detected bubble candidates by type.
///
/// Classification heuristics:
/// - **Speech bubble**: moderate roundness (0.4–0.8), moderate size, centered
/// - **Thought bubble**: high roundness (>0.7), often smaller, cloud-like
/// - **Caption box**: low roundness (<0.5), rectangular, often at top/bottom
/// - **Narration box**: elongated, at page edges, often with high confidence from OCR
pub struct BubbleAnalyzer {
    config: AnalyzerConfig,
}

impl BubbleAnalyzer {
    pub fn new(config: AnalyzerConfig) -> Self {
        Self { config }
    }

    /// Classify a list of bubble candidates.
    /// Returns the same list with bubble_type filled in.
    pub fn classify(&self, candidates: &[BubbleCandidate]) -> Vec<BubbleCandidate> {
        candidates.iter().map(|c| self.classify_one(c)).collect()
    }

    /// Classify a single bubble candidate.
    fn classify_one(&self, candidate: &BubbleCandidate) -> BubbleCandidate {
        let mut classified = candidate.clone();

        // Determine type based on shape characteristics
        let bubble_type = if self.is_thought_bubble(candidate) {
            BubbleType::Thought
        } else if self.is_caption_box(candidate) {
            BubbleType::Caption
        } else if self.is_narration_box(candidate) {
            BubbleType::Narration
        } else if self.is_speech_bubble(candidate) {
            BubbleType::Speech
        } else {
            BubbleType::Unknown
        };

        classified.bubble_type = bubble_type;
        classified
    }

    /// Check if candidate is a speech bubble.
    /// Speech bubbles are the most common type — rounded, moderate size, good roundness.
    fn is_speech_bubble(&self, candidate: &BubbleCandidate) -> bool {
        // Speech bubbles typically have good roundness but are not perfect circles
        let roundness_ok = candidate.roundness >= 0.4 && candidate.roundness < 0.85;
        // Usually not too elongated
        let aspect_ok = candidate.aspect_ratio >= 0.5 && candidate.aspect_ratio <= 2.5;
        // Moderate size
        let size_ok = candidate.area_fraction >= 0.005 && candidate.area_fraction <= 0.20;

        roundness_ok && aspect_ok && size_ok
    }

    /// Check if candidate is a thought bubble.
    /// Thought bubbles are cloud-like with high roundness.
    fn is_thought_bubble(&self, candidate: &BubbleCandidate) -> bool {
        let roundness_ok = candidate.roundness >= self.config.thought_roundness_min;
        // Thought bubbles are usually smaller
        let size_ok = candidate.area_fraction >= 0.002 && candidate.area_fraction <= 0.08;

        roundness_ok && size_ok
    }

    /// Check if candidate is a caption box.
    /// Caption boxes are rectangular, often at top or bottom of page.
    fn is_caption_box(&self, candidate: &BubbleCandidate) -> bool {
        // Caption boxes have low roundness (rectangular)
        let roundness_low = candidate.roundness < 0.5;
        // Typically wider than tall or tall and narrow
        let aspect_ok = (candidate.aspect_ratio >= self.config.caption_aspect_ratio_min
            && candidate.aspect_ratio <= self.config.caption_aspect_ratio_max)
            || (1.0 / candidate.aspect_ratio).max(candidate.aspect_ratio) > 2.0;
        // Often at top or bottom of page
        let at_top = candidate.center[1] < 0.25;
        let at_bottom = candidate.center[1] > 0.75;

        roundness_low && aspect_ok && (at_top || at_bottom)
    }

    /// Check if candidate is a narration box.
    /// Narration boxes are often at edges, elongated, and possibly from OCR context.
    fn is_narration_box(&self, candidate: &BubbleCandidate) -> bool {
        // Near page edges
        let near_left = candidate.bbox[0] < self.config.narration_edge_margin;
        let near_right =
            candidate.bbox[0] + candidate.bbox[2] > 1.0 - self.config.narration_edge_margin;
        let near_top = candidate.bbox[1] < self.config.narration_edge_margin;
        let near_bottom =
            candidate.bbox[1] + candidate.bbox[3] > 1.0 - self.config.narration_edge_margin;

        // Narration boxes tend to be elongated
        let elongated = (candidate
            .aspect_ratio
            .max(1.0 / candidate.aspect_ratio.max(0.1)))
            > 2.5;

        (near_left || near_right || near_top || near_bottom) && elongated
    }

    /// Get the configuration
    pub fn config(&self) -> &AnalyzerConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_candidate(roundness: f64, aspect: f64, area: f64, cx: f64, cy: f64) -> BubbleCandidate {
        BubbleCandidate {
            bubble_index: 0,
            bubble_type: BubbleType::Unknown,
            bbox: [cx - 0.05, cy - 0.05, 0.1, 0.1],
            center: [cx, cy],
            area_fraction: area,
            contour: vec![],
            confidence: 0.8,
            aspect_ratio: aspect,
            roundness,
        }
    }

    #[test]
    fn test_classify_speech_bubble() {
        let analyzer = BubbleAnalyzer::default();
        let candidate = make_candidate(0.6, 1.5, 0.05, 0.5, 0.5);
        let result = analyzer.classify_one(&candidate);
        assert_eq!(result.bubble_type, BubbleType::Speech);
    }

    #[test]
    fn test_classify_thought_bubble() {
        let analyzer = BubbleAnalyzer::default();
        let candidate = make_candidate(0.85, 1.0, 0.02, 0.5, 0.5);
        let result = analyzer.classify_one(&candidate);
        assert_eq!(result.bubble_type, BubbleType::Thought);
    }

    #[test]
    fn test_classify_caption_box() {
        let analyzer = BubbleAnalyzer::default();
        let candidate = make_candidate(0.3, 3.0, 0.03, 0.5, 0.1);
        let result = analyzer.classify_one(&candidate);
        assert_eq!(result.bubble_type, BubbleType::Caption);
    }

    #[test]
    fn test_classify_narration_box() {
        let analyzer = BubbleAnalyzer::default();
        let mut candidate = make_candidate(0.2, 6.0, 0.015, 0.15, 0.025);
        candidate.bbox = [0.0, 0.0, 0.3, 0.05];
        candidate.center = [0.15, 0.025];
        candidate.aspect_ratio = 6.0;
        let result = analyzer.classify_one(&candidate);
        assert_eq!(result.bubble_type, BubbleType::Narration);
    }
}

impl Default for BubbleAnalyzer {
    fn default() -> Self {
        Self::new(AnalyzerConfig::default())
    }
}
