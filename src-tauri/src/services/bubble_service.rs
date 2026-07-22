use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use image::DynamicImage;
use sqlx::SqlitePool;
use tauri::Emitter;
use tokio::sync::Mutex;

use crate::bubble_detection::{
    BubbleAnalyzer, BubbleCache, BubbleCacheKey, BubbleCandidate, BubbleDetector, BubbleMatcher,
    BubblePageResult, BubbleTextMatch, DetectionConfig,
};
use crate::error::{AppError, AppResult};
use crate::ocr::backend::OcrBlock;

/// Progress event for bubble detection
#[derive(Debug, Clone, serde::Serialize)]
pub struct BubbleProgressEvent {
    pub page_id: i64,
    pub page_number: u32,
    pub total_pages: u32,
    pub status: String,
    pub bubbles_found: u32,
    pub matched_blocks: u32,
    pub processing_time_ms: u64,
    pub error: Option<String>,
}

/// Debug info for bubble detection on a single page
#[derive(Debug, Clone, serde::Serialize)]
pub struct BubbleDebugResult {
    pub page_id: i64,
    pub page_number: u32,
    pub total_bubbles: usize,
    pub matched_bubbles: usize,
    pub processing_time_ms: u64,
    pub bubble_types: Vec<String>,
    pub detection_config: DetectionConfig,
}

/// High-level Bubble Detection service trait
#[async_trait::async_trait]
pub trait BubbleService: Send + Sync {
    /// Detect bubbles on a single page
    async fn detect_on_page(
        &self,
        page_id: i64,
        page_number: u32,
        comic_id: i64,
        total_pages: u32,
    ) -> AppResult<Vec<BubbleCandidate>>;

    /// Detect bubbles on all pages of a comic
    async fn detect_on_comic(&self, comic_id: i64) -> AppResult<BubbleRunStats>;

    /// Get debug info for a page
    async fn get_debug_info(
        &self,
        page_id: i64,
        page_number: u32,
    ) -> AppResult<Option<BubbleDebugResult>>;

    /// Get stored bubbles for a page
    async fn get_page_bubbles(&self, page_id: i64) -> AppResult<Vec<BubbleCandidate>>;

    /// Cancel all operations
    fn cancel(&self);

    /// Update detection configuration
    async fn update_config(&self, config: DetectionConfig);
}

/// Statistics for a bubble detection run
#[derive(Debug, Clone, serde::Serialize)]
pub struct BubbleRunStats {
    pub total_pages: i64,
    pub processed_pages: i64,
    pub total_bubbles: i64,
    pub total_matches: i64,
    pub total_processing_time_ms: i64,
}

/// Implementation of BubbleService
pub struct BubbleServiceImpl {
    db: SqlitePool,
    detector: Arc<Mutex<BubbleDetector>>,
    analyzer: Arc<Mutex<BubbleAnalyzer>>,
    matcher: Arc<Mutex<BubbleMatcher>>,
    cache: Arc<Mutex<BubbleCache>>,
    cancel_flag: Arc<AtomicBool>,
    app_handle: Option<tauri::AppHandle>,
}

impl BubbleServiceImpl {
    pub fn new(db: SqlitePool) -> Self {
        Self {
            db,
            detector: Arc::new(Mutex::new(BubbleDetector::new(DetectionConfig::default()))),
            analyzer: Arc::new(Mutex::new(BubbleAnalyzer::default())),
            matcher: Arc::new(Mutex::new(BubbleMatcher::default())),
            cache: Arc::new(Mutex::new(BubbleCache::default())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            app_handle: None,
        }
    }

    pub fn set_app_handle(&mut self, handle: tauri::AppHandle) {
        self.app_handle = Some(handle);
    }

    fn emit_progress(&self, event: BubbleProgressEvent) {
        if let Some(handle) = &self.app_handle {
            let _ = handle.emit("bubble:progress", event);
        }
    }

    /// Load a page image by ID
    async fn load_page_image(&self, page_id: i64) -> AppResult<DynamicImage> {
        let page_info = sqlx::query_as::<_, (i64, i64, Option<String>)>(
            "SELECT comic_id, page_number, image_hash FROM pages WHERE id = ?",
        )
        .bind(page_id)
        .fetch_optional(&self.db)
        .await?
        .ok_or_else(|| AppError::InternalError(format!("Page {} not found", page_id)))?;

        let (comic_id, page_number, _hash) = page_info;

        let app_cache_dir =
            std::path::PathBuf::from(std::env::var("KOMIK_AI_CACHE_DIR").unwrap_or_else(|_| {
                directories::ProjectDirs::from("com", "komik-ai", "Komik AI")
                    .map(|d| d.cache_dir().to_string_lossy().to_string())
                    .unwrap_or_else(|| {
                        std::env::temp_dir()
                            .join("komik-ai-cache")
                            .to_string_lossy()
                            .to_string()
                    })
            }));

        let page_cache_dir = app_cache_dir.join(comic_id.to_string()).join("pages");
        let page_path = page_cache_dir.join(format!("{:04}.jpg", page_number));

        if page_path.exists() {
            return image::open(&page_path)
                .map_err(|e| AppError::OcrError(format!("Failed to load page: {}", e)));
        }

        for ext in &["png", "webp", "avif", "bmp", "jpeg"] {
            let alt_path = page_cache_dir.join(format!("{:04}.{}", page_number, ext));
            if alt_path.exists() {
                return image::open(&alt_path)
                    .map_err(|e| AppError::OcrError(format!("Failed to load page: {}", e)));
            }
        }

        Err(AppError::OcrError(format!(
            "Page image not found for page_id={}",
            page_id
        )))
    }

    /// Get OCR blocks for a page from the database
    async fn get_ocr_blocks(&self, page_id: i64) -> AppResult<Vec<OcrBlock>> {
        let rows =
            sqlx::query_as::<_, (u32, String, f64, f64, f64, f64, f64, f64, Option<String>)>(
                r#"SELECT b.block_index, b.text, b.confidence,
                      b.bbox_x, b.bbox_y, b.bbox_width, b.bbox_height,
                      b.rotation, b.language
               FROM ocr_blocks b
               JOIN ocr_pages p ON b.ocr_page_id = p.id
               WHERE p.page_id = ? AND p.status = 'completed'
               ORDER BY b.block_index"#,
            )
            .bind(page_id)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppError::DatabaseError(format!("Failed to load OCR blocks: {}", e)))?;

        Ok(rows
            .into_iter()
            .map(|(idx, text, conf, bx, by, bw, bh, rot, lang)| OcrBlock {
                block_index: idx,
                text,
                confidence: conf,
                bbox_x: bx,
                bbox_y: by,
                bbox_width: bw,
                bbox_height: bh,
                rotation: rot,
                language: lang,
            })
            .collect())
    }

    /// Compute a hash from OCR blocks to detect changes
    fn compute_ocr_hash(&self, blocks: &[OcrBlock]) -> String {
        use blake3::Hasher;
        let mut hasher = Hasher::new();
        for block in blocks {
            hasher.update(&block.block_index.to_le_bytes());
            hasher.update(block.text.as_bytes());
        }
        hasher.finalize().to_string()
    }
}

#[async_trait::async_trait]
impl BubbleService for BubbleServiceImpl {
    async fn detect_on_page(
        &self,
        page_id: i64,
        page_number: u32,
        comic_id: i64,
        total_pages: u32,
    ) -> AppResult<Vec<BubbleCandidate>> {
        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        let start = std::time::Instant::now();

        // 1. Load page image
        let image = self.load_page_image(page_id).await?;

        // 2. Get OCR blocks for this page
        let ocr_blocks = self.get_ocr_blocks(page_id).await?;
        let ocr_hash = self.compute_ocr_hash(&ocr_blocks);

        // 3. Compute page image hash
        let page_hash = self.compute_image_hash(&image);

        // 4. Check cache
        let cache_key = BubbleCacheKey::new(page_id, &page_hash, &ocr_hash);
        {
            let mut cache = self.cache.lock().await;
            if let Some(cached) = cache.get(&cache_key) {
                tracing::debug!("Bubble cache hit for page {}", page_id);
                return Ok(cached.bubbles.clone());
            }
        }

        // 5. Detect bubble candidates
        let detector = self.detector.lock().await;
        let candidates = detector.detect(&image)?;

        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        // 6. Classify bubble types
        let analyzer = self.analyzer.lock().await;
        let classified = analyzer.classify(&candidates);

        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        // 7. Match with OCR blocks
        let matcher = self.matcher.lock().await;
        let matches = if !ocr_blocks.is_empty() {
            matcher.match_bubbles(&classified, &ocr_blocks)
        } else {
            vec![]
        };

        let elapsed = start.elapsed().as_millis() as u64;

        // 8. Cache results
        {
            let mut cache = self.cache.lock().await;
            cache.insert(
                cache_key,
                BubblePageResult {
                    page_id,
                    page_hash,
                    ocr_hash,
                    bubbles: classified.clone(),
                    matches: matches.clone(),
                    engine_version: "1.0.0".to_string(),
                    processing_time_ms: elapsed,
                },
            );
        }

        // 9. Store in database
        self.store_results(page_id, comic_id, &classified, &matches, elapsed)
            .await;

        // 10. Emit progress
        self.emit_progress(BubbleProgressEvent {
            page_id,
            page_number,
            total_pages,
            status: "completed".to_string(),
            bubbles_found: classified.len() as u32,
            matched_blocks: matches.len() as u32,
            processing_time_ms: elapsed,
            error: None,
        });

        Ok(classified)
    }

    async fn detect_on_comic(&self, comic_id: i64) -> AppResult<BubbleRunStats> {
        self.cancel_flag.store(false, Ordering::SeqCst);

        let pages = sqlx::query_as::<_, (i64, i64)>(
            "SELECT id, page_number FROM pages WHERE comic_id = ? ORDER BY page_number",
        )
        .bind(comic_id)
        .fetch_all(&self.db)
        .await?;

        let total_pages = pages.len() as u32;
        let mut processed = 0i64;
        let mut total_bubbles = 0i64;
        let total_matches = 0i64;
        let total_time = 0i64;

        for (page_id, page_number) in &pages {
            if self.cancel_flag.load(Ordering::SeqCst) {
                break;
            }

            match self
                .detect_on_page(*page_id, *page_number as u32, comic_id, total_pages)
                .await
            {
                Ok(bubbles) => {
                    processed += 1;
                    total_bubbles += bubbles.len() as i64;
                }
                Err(e) => {
                    tracing::warn!("Bubble detection failed for page {}: {}", page_id, e);
                    self.emit_progress(BubbleProgressEvent {
                        page_id: *page_id,
                        page_number: *page_number as u32,
                        total_pages,
                        status: "failed".to_string(),
                        bubbles_found: 0,
                        matched_blocks: 0,
                        processing_time_ms: 0,
                        error: Some(e.to_string()),
                    });
                }
            }
        }

        Ok(BubbleRunStats {
            total_pages: total_pages as i64,
            processed_pages: processed,
            total_bubbles,
            total_matches,
            total_processing_time_ms: total_time,
        })
    }

    async fn get_debug_info(
        &self,
        page_id: i64,
        page_number: u32,
    ) -> AppResult<Option<BubbleDebugResult>> {
        let bubbles = self.get_page_bubbles(page_id).await?;

        if bubbles.is_empty() {
            return Ok(None);
        }

        Ok(Some(BubbleDebugResult {
            page_id,
            page_number,
            total_bubbles: bubbles.len(),
            matched_bubbles: 0, // Would need matches from DB
            processing_time_ms: 0,
            bubble_types: bubbles
                .iter()
                .map(|b| format!("{:?}", b.bubble_type))
                .collect(),
            detection_config: DetectionConfig::default(),
        }))
    }

    async fn get_page_bubbles(&self, page_id: i64) -> AppResult<Vec<BubbleCandidate>> {
        let rows = sqlx::query_as::<_, BubbleCandidateRow>(
            r#"SELECT bubble_index, bubble_type, bbox_x, bbox_y, bbox_width, bbox_height,
                      center_x, center_y, area_fraction, confidence, aspect_ratio, roundness, contour_json
               FROM bubble_regions
               WHERE page_id = ?
               ORDER BY bubble_index"#
        )
        .bind(page_id)
        .fetch_all(&self.db)
        .await?;

        Ok(rows.into_iter().map(|r| r.into_candidate()).collect())
    }

    fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }

    async fn update_config(&self, config: DetectionConfig) {
        let mut detector = self.detector.lock().await;
        *detector = BubbleDetector::new(config);
    }
}

impl BubbleServiceImpl {
    fn compute_image_hash(&self, image: &DynamicImage) -> String {
        use blake3::Hasher;
        let mut hasher = Hasher::new();
        hasher.update(&image.width().to_le_bytes());
        hasher.update(&image.height().to_le_bytes());
        let raw = image.to_rgba8();
        hasher.update(&raw);
        hasher.finalize().to_string()
    }

    async fn store_results(
        &self,
        page_id: i64,
        comic_id: i64,
        bubbles: &[BubbleCandidate],
        matches: &[BubbleTextMatch],
        elapsed_ms: u64,
    ) {
        // Store in bubble_runs
        let config_json = serde_json::to_string(&DetectionConfig::default()).unwrap_or_default();

        let _run_id = sqlx::query(
            r#"INSERT INTO bubble_runs (page_id, comic_id, total_bubbles, matched_bubbles,
               total_ocr_blocks, detection_config, processing_time_ms, status, finished_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, 'completed', datetime('now'))"#,
        )
        .bind(page_id)
        .bind(comic_id)
        .bind(bubbles.len() as i64)
        .bind(matches.len() as i64)
        .bind(0i64)
        .bind(&config_json)
        .bind(elapsed_ms as i64)
        .execute(&self.db)
        .await;

        if let Err(e) = _run_id {
            tracing::warn!("Failed to store bubble run: {}", e);
            return;
        }

        // Delete old bubble data for this page
        let _ = sqlx::query("DELETE FROM bubble_links WHERE bubble_region_id IN (SELECT id FROM bubble_regions WHERE page_id = ?)")
            .bind(page_id)
            .execute(&self.db)
            .await;

        let _ = sqlx::query("DELETE FROM bubble_regions WHERE page_id = ?")
            .bind(page_id)
            .execute(&self.db)
            .await;

        // Insert bubble regions
        for bubble in bubbles {
            let contour_json = serde_json::to_string(&bubble.contour).unwrap_or_default();
            let bubble_type_str = match bubble.bubble_type {
                crate::bubble_detection::detector::BubbleType::Speech => "speech",
                crate::bubble_detection::detector::BubbleType::Thought => "thought",
                crate::bubble_detection::detector::BubbleType::Caption => "caption",
                crate::bubble_detection::detector::BubbleType::Narration => "narration",
                crate::bubble_detection::detector::BubbleType::Unknown => "unknown",
            };

            let _region_id = sqlx::query(
                r#"INSERT INTO bubble_regions (page_id, bubble_index, bubble_type,
                   bbox_x, bbox_y, bbox_width, bbox_height,
                   center_x, center_y, area_fraction, confidence, aspect_ratio, roundness, contour_json)
                   VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
            )
            .bind(page_id)
            .bind(bubble.bubble_index as i64)
            .bind(bubble_type_str)
            .bind(bubble.bbox[0])
            .bind(bubble.bbox[1])
            .bind(bubble.bbox[2])
            .bind(bubble.bbox[3])
            .bind(bubble.center[0])
            .bind(bubble.center[1])
            .bind(bubble.area_fraction)
            .bind(bubble.confidence)
            .bind(bubble.aspect_ratio)
            .bind(bubble.roundness)
            .bind(&contour_json)
            .execute(&self.db)
            .await;

            if let Err(e) = _region_id {
                tracing::warn!("Failed to insert bubble region: {}", e);
            }
        }

        // Insert bubble links
        for (i, m) in matches.iter().enumerate() {
            let _ = sqlx::query(
                r#"INSERT INTO bubble_links (bubble_region_id, iou_score, centroid_distance,
                   overlap_fraction, match_confidence, match_order)
                   VALUES ((SELECT id FROM bubble_regions WHERE page_id = ? AND bubble_index = ? LIMIT 1),
                   ?, ?, ?, ?, ?)"#
            )
            .bind(page_id)
            .bind(m.bubble_index as i64)
            .bind(m.iou)
            .bind(m.centroid_distance)
            .bind(m.overlap_fraction)
            .bind(m.confidence)
            .bind(i as i64)
            .execute(&self.db)
            .await;
        }
    }
}

/// Helper row type for reading bubbles from DB
#[derive(sqlx::FromRow)]
struct BubbleCandidateRow {
    bubble_index: i64,
    bubble_type: String,
    bbox_x: f64,
    bbox_y: f64,
    bbox_width: f64,
    bbox_height: f64,
    center_x: f64,
    center_y: f64,
    area_fraction: f64,
    confidence: f64,
    aspect_ratio: f64,
    roundness: f64,
    contour_json: Option<String>,
}

impl BubbleCandidateRow {
    fn into_candidate(self) -> BubbleCandidate {
        let contour: Vec<[f64; 2]> = self
            .contour_json
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let bubble_type = match self.bubble_type.as_str() {
            "speech" => crate::bubble_detection::detector::BubbleType::Speech,
            "thought" => crate::bubble_detection::detector::BubbleType::Thought,
            "caption" => crate::bubble_detection::detector::BubbleType::Caption,
            "narration" => crate::bubble_detection::detector::BubbleType::Narration,
            _ => crate::bubble_detection::detector::BubbleType::Unknown,
        };

        BubbleCandidate {
            bubble_index: self.bubble_index as u32,
            bubble_type,
            bbox: [self.bbox_x, self.bbox_y, self.bbox_width, self.bbox_height],
            center: [self.center_x, self.center_y],
            area_fraction: self.area_fraction,
            contour,
            confidence: self.confidence,
            aspect_ratio: self.aspect_ratio,
            roundness: self.roundness,
        }
    }
}
