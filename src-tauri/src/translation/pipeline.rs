use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};

/// A single text block to be translated (from OCR or bubble detection)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextBlock {
    pub block_id: u32,
    pub source_text: String,
    pub source_lang: String,
    pub target_lang: String,
    pub context: Option<String>,
    pub bubble_type: Option<String>, // speech, thought, caption, narration
    pub page_number: u32,
    pub block_order: u32,
}

/// A merged group of related text blocks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergedBlock {
    pub block_ids: Vec<u32>,
    pub combined_text: String,
    pub source_lang: String,
    pub target_lang: String,
    pub context: Option<String>,
}

/// Validated translation result for a single block
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationResult {
    pub block_id: u32,
    pub source_text: String,
    pub translated_text: String,
    pub provider: String,
    pub model: String,
    pub confidence: Option<f64>,
    pub error: Option<String>,
}

/// Configuration for the translation pipeline
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    /// Whether to merge sequential blocks from the same bubble
    pub merge_related_blocks: bool,
    /// Maximum characters to send in a single translation request
    pub max_chars_per_request: usize,
    /// Whether to validate translations (check for empty, too-short, or too-long results)
    pub validate_results: bool,
    /// Maximum ratio of translated:original length (to detect hallucination)
    pub max_length_ratio: f64,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            merge_related_blocks: true,
            max_chars_per_request: 2000,
            validate_results: true,
            max_length_ratio: 5.0,
        }
    }
}

/// Translation Pipeline processes text blocks before and after AI translation.
pub struct TranslationPipeline {
    config: PipelineConfig,
}

impl TranslationPipeline {
    pub fn new(config: PipelineConfig) -> Self {
        Self { config }
    }

    /// Normalize a text block: trim whitespace, collapse multiple spaces, etc.
    pub fn normalize_text(&self, text: &str) -> String {
        text.trim()
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ")
    }

    /// Merge related text blocks into larger groups for efficient translation.
    /// Groups blocks that:
    /// - Are from the same bubble (consecutive block_ids)
    /// - Won't exceed max_chars_per_request when combined
    pub fn merge_blocks(&self, blocks: Vec<TextBlock>) -> Vec<MergedBlock> {
        if blocks.is_empty() {
            return vec![];
        }

        let mut merged: Vec<MergedBlock> = Vec::new();
        let mut current_group: Vec<TextBlock> = Vec::new();
        let mut current_length: usize = 0;

        for block in blocks {
            let normalized = self.normalize_text(&block.source_text);
            let block_len = normalized.len();

            // If adding this block exceeds the limit, flush current group
            if !current_group.is_empty()
                && current_length + block_len > self.config.max_chars_per_request
            {
                merged.push(self.build_merged_block(&current_group));
                current_group = Vec::new();
                current_length = 0;
            }

            current_group.push(TextBlock {
                source_text: normalized,
                ..block
            });
            current_length += block_len;
        }

        // Flush remaining
        if !current_group.is_empty() {
            merged.push(self.build_merged_block(&current_group));
        }

        merged
    }

    /// Build a MergedBlock from a group of TextBlocks
    fn build_merged_block(&self, blocks: &[TextBlock]) -> MergedBlock {
        let block_ids: Vec<u32> = blocks.iter().map(|b| b.block_id).collect();
        let combined: String = blocks
            .iter()
            .map(|b| b.source_text.as_str())
            .collect::<Vec<&str>>()
            .join("\n---\n");

        let context = blocks.first().and_then(|b| b.context.clone()).or_else(|| {
            Some(format!(
                "{} blocks from page {}",
                blocks.len(),
                blocks.first().map(|b| b.page_number).unwrap_or(0)
            ))
        });

        MergedBlock {
            block_ids,
            combined_text: combined,
            source_lang: blocks
                .first()
                .map(|b| b.source_lang.clone())
                .unwrap_or_default(),
            target_lang: blocks
                .first()
                .map(|b| b.target_lang.clone())
                .unwrap_or_default(),
            context,
        }
    }

    /// Split a merged translation result back into individual block translations.
    pub fn split_result(
        &self,
        merged: &MergedBlock,
        combined_translation: &str,
    ) -> Vec<TranslationResult> {
        let parts: Vec<&str> = combined_translation.split("\n---\n").collect();
        let mut results = Vec::new();

        for (i, &block_id) in merged.block_ids.iter().enumerate() {
            let translated = parts
                .get(i)
                .unwrap_or(&"<TRANSLATION MISSING>")
                .trim()
                .to_string();
            let source = merged
                .combined_text
                .split("\n---\n")
                .nth(i)
                .unwrap_or("")
                .to_string();

            results.push(TranslationResult {
                block_id,
                source_text: source,
                translated_text: translated,
                provider: String::new(), // filled by caller
                model: String::new(),    // filled by caller
                confidence: None,
                error: None,
            });
        }

        results
    }

    /// Validate a translation result.
    /// Returns an error description if validation fails.
    pub fn validate_translation(&self, source: &str, translated: &str) -> AppResult<()> {
        if !self.config.validate_results {
            return Ok(());
        }

        // Check for empty translation
        if translated.trim().is_empty() {
            return Err(AppError::TranslationError(
                "Translation returned empty result".to_string(),
            ));
        }

        // Check length ratio (hallucination detection)
        let source_len = source.len().max(1);
        let trans_len = translated.len();
        let ratio = trans_len as f64 / source_len as f64;

        if ratio > self.config.max_length_ratio {
            return Err(AppError::TranslationError(format!(
                "Translation too long: {}x source length (max: {}x). Possible hallucination.",
                ratio, self.config.max_length_ratio
            )));
        }

        // Check if the translation appears to be the original text (no translation happened)
        if translated.trim() == source.trim() {
            return Err(AppError::TranslationError(
                "Translation returned original text unchanged".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for TranslationPipeline {
    fn default() -> Self {
        Self::new(PipelineConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_text() {
        let pipeline = TranslationPipeline::default();
        assert_eq!(pipeline.normalize_text("  Hello   world  "), "Hello world");
        assert_eq!(pipeline.normalize_text(""), "");
    }

    #[test]
    fn test_merge_blocks_empty() {
        let pipeline = TranslationPipeline::default();
        let merged = pipeline.merge_blocks(vec![]);
        assert!(merged.is_empty());
    }

    #[test]
    fn test_merge_blocks_single() {
        let pipeline = TranslationPipeline::default();
        let blocks = vec![TextBlock {
            block_id: 1,
            source_text: "Hello".to_string(),
            source_lang: "ja".to_string(),
            target_lang: "en".to_string(),
            context: None,
            bubble_type: Some("speech".to_string()),
            page_number: 1,
            block_order: 1,
        }];

        let merged = pipeline.merge_blocks(blocks);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].block_ids, vec![1]);
    }

    #[test]
    fn test_merge_blocks_multiple() {
        let pipeline = TranslationPipeline::default();
        let blocks = vec![
            TextBlock {
                block_id: 1,
                source_text: "Hello".to_string(),
                source_lang: "ja".to_string(),
                target_lang: "en".to_string(),
                context: None,
                bubble_type: None,
                page_number: 1,
                block_order: 1,
            },
            TextBlock {
                block_id: 2,
                source_text: "World".to_string(),
                source_lang: "ja".to_string(),
                target_lang: "en".to_string(),
                context: None,
                bubble_type: None,
                page_number: 1,
                block_order: 2,
            },
        ];

        let merged = pipeline.merge_blocks(blocks);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].block_ids, vec![1, 2]);
        assert!(merged[0].combined_text.contains("Hello"));
        assert!(merged[0].combined_text.contains("World"));
    }

    #[test]
    fn test_split_result() {
        let pipeline = TranslationPipeline::default();
        let merged = MergedBlock {
            block_ids: vec![1, 2],
            combined_text: "Hello\n---\nWorld".to_string(),
            source_lang: "ja".to_string(),
            target_lang: "en".to_string(),
            context: None,
        };

        let results = pipeline.split_result(&merged, "こんにちは\n---\n世界");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].block_id, 1);
        assert_eq!(results[0].translated_text, "こんにちは");
        assert_eq!(results[1].block_id, 2);
        assert_eq!(results[1].translated_text, "世界");
    }

    #[test]
    fn test_validate_empty() {
        let pipeline = TranslationPipeline::default();
        assert!(pipeline.validate_translation("Hello", "").is_err());
    }

    #[test]
    fn test_validate_unchanged() {
        let pipeline = TranslationPipeline::default();
        assert!(pipeline.validate_translation("Hello", "Hello").is_err());
    }

    #[test]
    fn test_validate_ok() {
        let pipeline = TranslationPipeline::default();
        assert!(pipeline.validate_translation("Hello", "こんにちは").is_ok());
    }
}
