use async_trait::async_trait;
use image::DynamicImage;
use serde::{Deserialize, Serialize};

use crate::error::AppResult;

/// A single text block detected by OCR
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrBlock {
    pub block_index: u32,
    pub text: String,
    pub confidence: f64,
    pub bbox_x: f64,
    pub bbox_y: f64,
    pub bbox_width: f64,
    pub bbox_height: f64,
    pub rotation: f64,
    pub language: Option<String>,
}

/// Result of OCR processing for a single page
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrResult {
    pub blocks: Vec<OcrBlock>,
    pub processing_time_ms: u64,
    pub average_confidence: f64,
    pub engine: String,
    pub engine_version: String,
}

/// Metadata about a backend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendInfo {
    pub name: String,
    pub version: String,
    pub available: bool,
    pub supported_languages: Vec<String>,
    pub description: String,
}

/// OCR backend trait — all OCR engines implement this
#[async_trait]
pub trait OcrBackend: Send + Sync {
    /// Get backend metadata
    fn info(&self) -> BackendInfo;

    /// Recognize text from an image
    async fn recognize(&self, image: &DynamicImage) -> AppResult<OcrResult>;

    /// Check if the backend is available on this system
    fn is_available(&self) -> bool {
        true
    }
}

// ─── Mock OCR Backend ─────────────────────────────────────────────────────

/// Mock OCR backend for development and testing.
/// Returns simulated OCR data without needing any real OCR engine.
pub struct MockOcrBackend {
    pub simulate_processing_ms: u64,
}

impl MockOcrBackend {
    pub fn new() -> Self {
        Self {
            simulate_processing_ms: 50,
        }
    }
}

impl Default for MockOcrBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl OcrBackend for MockOcrBackend {
    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "MockOCR".to_string(),
            version: "1.0.0".to_string(),
            available: true,
            supported_languages: vec!["ja".to_string(), "en".to_string()],
            description:
                "Mock OCR backend for development and testing. Returns simulated text blocks."
                    .to_string(),
        }
    }

    async fn recognize(&self, image: &DynamicImage) -> AppResult<OcrResult> {
        let start = std::time::Instant::now();

        // Simulate processing delay
        if self.simulate_processing_ms > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(
                self.simulate_processing_ms,
            ))
            .await;
        }

        let (width, height) = (image.width(), image.height());
        let num_blocks = 3;

        let blocks: Vec<OcrBlock> = (0..num_blocks)
            .map(|i| {
                let block_height = height as f64 / (num_blocks as f64 + 1.0);
                OcrBlock {
                    block_index: i,
                    text: format!(
                        "[Mock OCR] Text block {} — detected at ({}, {})",
                        i + 1,
                        (width as f64 * 0.1) as u32,
                        (block_height * (i as f64 + 0.5)) as u32
                    ),
                    confidence: 0.75 + (i as f64 * 0.08), // 0.75, 0.83, 0.91
                    bbox_x: width as f64 * 0.05,
                    bbox_y: block_height * (i as f64 + 0.3),
                    bbox_width: width as f64 * 0.9,
                    bbox_height: block_height * 0.4,
                    rotation: 0.0,
                    language: Some("ja".to_string()),
                }
            })
            .collect();

        let avg_conf = blocks.iter().map(|b| b.confidence).sum::<f64>() / blocks.len() as f64;
        let elapsed = start.elapsed().as_millis() as u64;

        Ok(OcrResult {
            blocks,
            processing_time_ms: elapsed,
            average_confidence: avg_conf,
            engine: "mock".to_string(),
            engine_version: "1.0.0".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_backend() {
        let backend = MockOcrBackend::new();
        let img = DynamicImage::new_rgb8(800, 1200);
        let result = backend.recognize(&img).await.unwrap();
        assert_eq!(result.blocks.len(), 3);
        assert!(result.average_confidence > 0.0);
        assert!(result.processing_time_ms >= 0);
    }

    #[tokio::test]
    async fn test_mock_backend_info() {
        let backend = MockOcrBackend::new();
        let info = backend.info();
        assert_eq!(info.name, "MockOCR");
        assert!(info.available);
    }
}
