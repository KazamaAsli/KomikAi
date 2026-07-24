use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use image::DynamicImage;
use sqlx::SqlitePool;

use super::backend::{BackendInfo, MockOcrBackend, OcrBackend, OcrResult};
use super::preprocess::{PreprocessConfig, PreprocessPipeline};
use super::tesseract::TesseractBackend;
use crate::error::{AppError, AppResult};
use crate::models::OcrRegion;

/// Configuration for the OCR engine
#[derive(Debug, Clone)]
pub struct OcrEngineConfig {
    /// Which backend to use
    pub backend_name: String,
    /// Preprocessing configuration
    pub preprocess_config: PreprocessConfig,
    /// Whether to cache results by page hash
    pub enable_cache: bool,
    /// Minimum confidence to store a block (blocks below this are discarded)
    pub min_confidence: f64,
}

impl Default for OcrEngineConfig {
    fn default() -> Self {
        // Auto-detect the best available backend name.
        // Uses the cached global check — does NOT create a new Tesseract instance.
        let backend_name = if super::tesseract::is_tesseract_available() {
            "tesseract".to_string()
        } else {
            "mock".to_string()
        };

        Self {
            backend_name,
            preprocess_config: PreprocessConfig::default(),
            enable_cache: true,
            min_confidence: 0.3,
        }
    }
}

/// The OCR Engine orchestrator.
///
/// Coordinates:
/// 1. Page image retrieval (provided externally)
/// 2. Preprocessing (grayscale, contrast, noise reduction, threshold)
/// 3. Backend OCR recognition (trait-based, swappable)
/// 4. Result caching by page hash
/// 5. Database persistence
/// 6. Cancellation support
pub struct OcrEngine {
    backend: Box<dyn OcrBackend>,
    config: OcrEngineConfig,
    pub(crate) db: SqlitePool,
    pub(crate) cancel_flag: Arc<AtomicBool>,
}

impl OcrEngine {
    /// Create a new OCR engine with the given backend, config, and database.
    pub fn new(backend: Box<dyn OcrBackend>, config: OcrEngineConfig, db: SqlitePool) -> Self {
        Self {
            backend,
            config,
            db,
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Create a new OCR engine with default (mock) backend and default config.
    pub fn new_default(db: SqlitePool) -> Self {
        Self::new(
            Box::new(MockOcrBackend::new()),
            OcrEngineConfig::default(),
            db,
        )
    }

    /// Get the database pool reference
    pub fn db(&self) -> &SqlitePool {
        &self.db
    }

    /// Check if the engine has been cancelled
    pub fn is_cancelled(&self) -> bool {
        self.cancel_flag.load(Ordering::SeqCst)
    }

    /// Get the cancel flag for this engine
    pub fn cancel_flag(&self) -> Arc<AtomicBool> {
        self.cancel_flag.clone()
    }

    /// Cancel any in-progress OCR operations
    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }

    /// Reset the cancel flag for a new operation
    pub fn reset_cancel(&self) {
        self.cancel_flag.store(false, Ordering::SeqCst);
    }

    /// Get backend information
    pub fn backend_info(&self) -> BackendInfo {
        self.backend.info()
    }

    /// Get current engine configuration
    pub fn config(&self) -> &OcrEngineConfig {
        &self.config
    }

    /// Update preprocessing configuration
    pub fn set_preprocess_config(&mut self, config: PreprocessConfig) {
        self.config.preprocess_config = config;
    }

    /// Create the best available OCR backend.
    ///
    /// Selection order:
    /// 1. TesseractBackend — if Tesseract 5.x is installed and language data is available
    /// 2. MockOcrBackend — fallback for development/testing
    ///
    /// Uses a global cache for Tesseract availability — only checks once per process.
    pub fn create_auto_backend() -> Box<dyn OcrBackend> {
        if super::tesseract::is_tesseract_available() {
            tracing::info!("OCR backend: TesseractOCR (production)");
            Box::new(TesseractBackend::new())
        } else {
            tracing::warn!("Tesseract not available — falling back to MockOCR backend");
            Box::new(MockOcrBackend::new())
        }
    }

    /// Run OCR on a single page image.
    ///
    /// Steps:
    /// 1. Hash the page image for cache lookup
    /// 2. Check cache (if enabled): skip if hash matches existing result
    /// 3. Preprocess the image
    /// 4. Run OCR backend
    /// 5. Store results in database
    /// 6. Return the OCR result
    pub async fn recognize_page(
        &self,
        page_id: i64,
        image: &DynamicImage,
        _comic_id: i64,
        _page_number: u32,
    ) -> AppResult<OcrResult> {
        // Check cancellation
        if self.is_cancelled() {
            return Err(AppError::TaskCancelled);
        }

        // Compute page hash for caching
        let page_hash = self.compute_image_hash(image);

        // Check cache: if we already have results for this hash, return cached
        if self.config.enable_cache {
            if let Some(cached) = self.check_cache(&page_hash).await? {
                tracing::debug!(
                    "OCR cache hit for page {} (hash: {})",
                    page_id,
                    &page_hash[..16]
                );
                return Ok(cached);
            }
        }

        // Update status to processing
        self.update_page_status(page_id, "processing", None).await?;

        // Step 1: Preprocess the image
        let (processed, steps) = PreprocessPipeline::process(image, &self.config.preprocess_config);

        // Step 2: Check cancellation before expensive OCR call
        if self.is_cancelled() {
            self.update_page_status(page_id, "pending", None).await?;
            return Err(AppError::TaskCancelled);
        }

        // Step 3: Run OCR backend
        let mut result = self
            .backend
            .recognize(&processed)
            .await
            .map_err(|e| AppError::OcrError(format!("OCR recognition failed: {}", e)))?;

        // Step 4: Filter blocks below minimum confidence
        result
            .blocks
            .retain(|b| b.confidence >= self.config.min_confidence);

        // Step 5: Store results in database
        self.store_results(page_id, &page_hash, &result, &steps)
            .await?;

        // Mark as completed
        self.update_page_status(page_id, "completed", None).await?;

        tracing::info!(
            "OCR completed for page {}: {} blocks, avg confidence {:.2}, took {}ms",
            page_id,
            result.blocks.len(),
            result.average_confidence,
            result.processing_time_ms,
        );

        Ok(result)
    }

    /// Compute a hash for an image (blake3)
    fn compute_image_hash(&self, image: &DynamicImage) -> String {
        use blake3::Hasher;
        let mut hasher = Hasher::new();
        hasher.update(&image.width().to_le_bytes());
        hasher.update(&image.height().to_le_bytes());
        let raw = image.to_rgba8();
        hasher.update(&raw);
        hasher.finalize().to_string()
    }

    /// Check if we have cached OCR results for a given page hash.
    async fn check_cache(&self, page_hash: &str) -> AppResult<Option<OcrResult>> {
        let rows = sqlx::query_as::<_, (String, String, i64, f64, String)>(
            r#"SELECT p.status, p.engine_used, p.processing_time_ms, p.average_confidence, p.preprocess_pipeline
               FROM ocr_pages p
               WHERE p.page_hash = ? AND p.status = 'completed'
               ORDER BY p.updated_at DESC
               LIMIT 1"#
        )
        .bind(page_hash)
        .fetch_optional(self.db())
        .await?;

        match rows {
            Some((_status, engine, proc_time, avg_conf, _pipeline)) => {
                let blocks = sqlx::query_as::<_, (i64, String, f64, f64, f64, f64, f64, f64, Option<String>)>(
                    r#"SELECT block_index, text, confidence, bbox_x, bbox_y, bbox_width, bbox_height, rotation, language
                       FROM ocr_blocks
                       WHERE ocr_page_id = (
                           SELECT id FROM ocr_pages WHERE page_hash = ? ORDER BY updated_at DESC LIMIT 1
                       )
                       ORDER BY block_index"#
                )
                .bind(page_hash)
                .fetch_all(self.db())
                .await?;

                let ocr_blocks = blocks
                    .into_iter()
                    .enumerate()
                    .map(|(i, (_idx, text, conf, bx, by, bw, bh, _rot, lang))| {
                        super::backend::OcrBlock {
                            block_index: i as u32,
                            text,
                            confidence: conf,
                            bbox_x: bx,
                            bbox_y: by,
                            bbox_width: bw,
                            bbox_height: bh,
                            rotation: _rot,
                            language: lang,
                        }
                    })
                    .collect();

                Ok(Some(OcrResult {
                    blocks: ocr_blocks,
                    processing_time_ms: proc_time as u64,
                    average_confidence: avg_conf,
                    engine,
                    engine_version: "cached".to_string(),
                }))
            }
            None => Ok(None),
        }
    }

    /// Store OCR results in the database
    async fn store_results(
        &self,
        page_id: i64,
        page_hash: &str,
        result: &OcrResult,
        steps: &[String],
    ) -> AppResult<()> {
        let steps_json = serde_json::to_string(steps)?;

        // Insert or update ocr_pages
        let ocr_page_id = sqlx::query_scalar::<_, i64>(
            r#"INSERT INTO ocr_pages (page_id, page_hash, engine_used, engine_version, preprocess_pipeline,
               total_blocks, average_confidence, processing_time_ms, status)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'completed')
               ON CONFLICT(page_id) DO UPDATE SET
                   page_hash = excluded.page_hash,
                   engine_used = excluded.engine_used,
                   total_blocks = excluded.total_blocks,
                   average_confidence = excluded.average_confidence,
                   processing_time_ms = excluded.processing_time_ms,
                   status = 'completed',
                   updated_at = datetime('now')
               RETURNING id"#
        )
        .bind(page_id)
        .bind(page_hash)
        .bind(&result.engine)
        .bind(&result.engine_version)
        .bind(&steps_json)
        .bind(result.blocks.len() as i64)
        .bind(result.average_confidence)
        .bind(result.processing_time_ms as i64)
        .fetch_one(self.db())
        .await
        .map_err(|e| AppError::DatabaseError(format!("Failed to store OCR page: {}", e)))?;

        // Delete old blocks for this OCR page
        sqlx::query("DELETE FROM ocr_blocks WHERE ocr_page_id = ?")
            .bind(ocr_page_id)
            .execute(self.db())
            .await?;

        // Insert blocks
        for block in &result.blocks {
            sqlx::query(
                r#"INSERT INTO ocr_blocks (ocr_page_id, page_id, block_index, text, confidence,
                   bbox_x, bbox_y, bbox_width, bbox_height, rotation, language)
                   VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            )
            .bind(ocr_page_id)
            .bind(page_id)
            .bind(block.block_index as i64)
            .bind(&block.text)
            .bind(block.confidence)
            .bind(block.bbox_x)
            .bind(block.bbox_y)
            .bind(block.bbox_width)
            .bind(block.bbox_height)
            .bind(block.rotation)
            .bind(&block.language)
            .execute(self.db())
            .await?;
        }

        Ok(())
    }

    /// Update the status of an OCR page record
    async fn update_page_status(
        &self,
        page_id: i64,
        status: &str,
        error: Option<&str>,
    ) -> AppResult<()> {
        sqlx::query(
            "UPDATE ocr_pages SET status = ?, error_message = ?, updated_at = datetime('now') WHERE page_id = ?"
        )
        .bind(status)
        .bind(error)
        .bind(page_id)
        .execute(self.db())
        .await?;
        Ok(())
    }

    /// Get OCR results for a specific page from the database
    pub async fn get_page_results(&self, page_id: i64) -> AppResult<Option<OcrResult>> {
        let ocr_page = sqlx::query_as::<_, (i64, String, String, i64, f64, String)>(
            r#"SELECT id, engine_used, status, processing_time_ms, average_confidence, preprocess_pipeline
               FROM ocr_pages WHERE page_id = ? AND status = 'completed'
               ORDER BY updated_at DESC LIMIT 1"#
        )
        .bind(page_id)
        .fetch_optional(self.db())
        .await?;

        match ocr_page {
            Some((ocr_page_id, engine, _status, proc_time, avg_conf, _pipeline)) => {
                let blocks = sqlx::query_as::<_, (u32, String, f64, f64, f64, f64, f64, f64, Option<String>)>(
                    r#"SELECT block_index, text, confidence, bbox_x, bbox_y, bbox_width, bbox_height, rotation, language
                       FROM ocr_blocks WHERE ocr_page_id = ? ORDER BY block_index"#
                )
                .bind(ocr_page_id)
                .fetch_all(self.db())
                .await?;

                let ocr_blocks = blocks
                    .into_iter()
                    .map(
                        |(idx, text, conf, bx, by, bw, bh, rot, lang)| super::backend::OcrBlock {
                            block_index: idx,
                            text,
                            confidence: conf,
                            bbox_x: bx,
                            bbox_y: by,
                            bbox_width: bw,
                            bbox_height: bh,
                            rotation: rot,
                            language: lang,
                        },
                    )
                    .collect();

                Ok(Some(OcrResult {
                    blocks: ocr_blocks,
                    processing_time_ms: proc_time as u64,
                    average_confidence: avg_conf,
                    engine,
                    engine_version: "stored".to_string(),
                }))
            }
            None => Ok(None),
        }
    }

    /// Get OCR blocks mapped to OcrRegion format (for the reader UI)
    pub async fn get_page_regions(&self, page_id: i64) -> AppResult<Vec<OcrRegion>> {
        // Map ocr_blocks to OcrRegion struct via a manual query
        let rows =
            sqlx::query_as::<_, (i64, String, f64, f64, f64, f64, f64, f64, Option<String>)>(
                r#"SELECT b.block_index, b.text, b.confidence,
                      b.bbox_x, b.bbox_y, b.bbox_width, b.bbox_height,
                      b.rotation, b.language
               FROM ocr_blocks b
               JOIN ocr_pages p ON b.ocr_page_id = p.id
               WHERE p.page_id = ? AND p.status = 'completed'
               ORDER BY b.block_index"#,
            )
            .bind(page_id)
            .fetch_all(self.db())
            .await?;

        let regions: Vec<OcrRegion> = rows
            .into_iter()
            .map(|(idx, text, conf, bx, by, bw, bh, _rot, lang)| {
                OcrRegion {
                    id: 0, // will be set by DB on insert
                    page_id,
                    region_index: idx,
                    bbox_x: bx,
                    bbox_y: by,
                    bbox_width: bw,
                    bbox_height: bh,
                    original_text: text,
                    confidence: Some(conf),
                    source_language: lang,
                    ocr_engine_version: String::new(),
                    created_at: String::new(),
                    updated_at: String::new(),
                }
            })
            .collect();

        Ok(regions)
    }

    /// Get OCR statistics for a comic
    pub async fn get_comic_stats(&self, comic_id: i64) -> AppResult<OcrComicStats> {
        let row = sqlx::query_as::<_, (i64, i64, i64, f64, i64)>(
            r#"SELECT
                   COUNT(*) as total_pages,
                   SUM(CASE WHEN status = 'completed' THEN 1 ELSE 0 END) as completed_pages,
                   COALESCE(SUM(total_blocks), 0) as total_blocks,
                   COALESCE(AVG(average_confidence), 0.0) as avg_confidence,
                   COALESCE(SUM(processing_time_ms), 0) as total_time_ms
               FROM ocr_pages p
               JOIN pages pg ON p.page_id = pg.id
               WHERE pg.comic_id = ?"#,
        )
        .bind(comic_id)
        .fetch_one(self.db())
        .await?;

        Ok(OcrComicStats {
            total_pages: row.0,
            completed_pages: row.1,
            total_blocks: row.2,
            average_confidence: row.3,
            total_processing_time_ms: row.4,
        })
    }
}

/// OCR statistics for a comic
#[derive(Debug, Clone, serde::Serialize)]
pub struct OcrComicStats {
    pub total_pages: i64,
    pub completed_pages: i64,
    pub total_blocks: i64,
    pub average_confidence: f64,
    pub total_processing_time_ms: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_config_default() {
        let config = OcrEngineConfig::default();
        assert_eq!(config.backend_name, "mock");
        assert!(config.enable_cache);
        assert!((config.min_confidence - 0.3).abs() < f64::EPSILON);
    }

    #[test]
    fn test_cancel_flag_logic() {
        let flag = Arc::new(AtomicBool::new(false));
        assert!(!flag.load(Ordering::SeqCst));
        flag.store(true, Ordering::SeqCst);
        assert!(flag.load(Ordering::SeqCst));
        flag.store(false, Ordering::SeqCst);
        assert!(!flag.load(Ordering::SeqCst));
    }
}
