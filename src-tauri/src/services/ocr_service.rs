use std::sync::Arc;

use image::DynamicImage;
use sqlx::SqlitePool;
use tauri::Emitter;
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};
use crate::models::OcrRegion;
use crate::ocr::{
    BackendInfo, OcrBackend, OcrComicStats, OcrEngine, OcrEngineConfig, OcrResult, PreprocessConfig,
};

/// Tauri event payload for OCR progress
#[derive(Debug, Clone, serde::Serialize)]
pub struct OcrProgressEvent {
    pub comic_id: i64,
    pub page_id: i64,
    pub page_number: u32,
    pub total_pages: u32,
    pub status: String,
    pub blocks_found: u32,
    pub processing_time_ms: u64,
    pub error: Option<String>,
}

/// Debug info for a single OCR result
#[derive(Debug, Clone, serde::Serialize)]
pub struct OcrDebugInfo {
    pub page_id: i64,
    pub page_number: u32,
    pub engine: String,
    pub preprocessing_steps: Vec<String>,
    pub processing_time_ms: u64,
    pub blocks_count: u32,
    pub average_confidence: f64,
    pub image_dimensions: (u32, u32),
}

/// OCR Service — high-level interface for Tauri commands.
#[async_trait::async_trait]
pub trait OcrService: Send + Sync {
    fn backend_info(&self) -> BackendInfo;
    fn config(&self) -> OcrEngineConfig;
    async fn run_ocr_on_page(
        &self,
        comic_id: i64,
        page_id: i64,
        page_number: u32,
        total_pages: u32,
    ) -> AppResult<OcrResult>;
    async fn run_ocr_on_comic(&self, comic_id: i64) -> AppResult<OcrComicStats>;
    async fn get_page_results(&self, page_id: i64) -> AppResult<Option<OcrResult>>;
    async fn get_page_debug_info(
        &self,
        page_id: i64,
        page_number: u32,
    ) -> AppResult<Option<OcrDebugInfo>>;
    async fn get_comic_stats(&self, comic_id: i64) -> AppResult<OcrComicStats>;
    async fn get_page_regions(&self, page_id: i64) -> AppResult<Vec<OcrRegion>>;
    async fn update_config(&self, config: PreprocessConfig);
    fn cancel(&self);
    fn supports_language(&self, lang: &str) -> bool;
}

/// Implementation of OcrService
pub struct OcrServiceImpl {
    engine: Arc<Mutex<OcrEngine>>,
    app_handle: Option<tauri::AppHandle>,
}

impl OcrServiceImpl {
    /// Create a new OCR service with auto-detected backend.
    ///
    /// Automatically selects the best available backend:
    /// 1. TesseractBackend (if Tesseract 5.x is installed and configured)
    /// 2. MockOcrBackend (fallback for development/testing)
    pub fn new(db: SqlitePool, config: OcrEngineConfig) -> Self {
        let backend = OcrEngine::create_auto_backend();
        let engine = OcrEngine::new(backend, config, db);
        Self {
            engine: Arc::new(Mutex::new(engine)),
            app_handle: None,
        }
    }

    /// Create a new OCR service with a specific backend.
    pub fn new_with_backend(
        db: SqlitePool,
        backend: Box<dyn OcrBackend>,
        config: OcrEngineConfig,
    ) -> Self {
        let engine = OcrEngine::new(backend, config, db);
        Self {
            engine: Arc::new(Mutex::new(engine)),
            app_handle: None,
        }
    }

    pub fn set_app_handle(&mut self, handle: tauri::AppHandle) {
        self.app_handle = Some(handle);
    }

    fn emit_progress(&self, event: OcrProgressEvent) {
        if let Some(handle) = &self.app_handle {
            let _ = handle.emit("ocr:progress", event);
        }
    }
}

#[async_trait::async_trait]
impl OcrService for OcrServiceImpl {
    fn backend_info(&self) -> BackendInfo {
        // Delegate to the actual engine backend — no more hardcoded MockOCR
        if let Ok(engine) = self.engine.try_lock() {
            engine.backend_info()
        } else {
            tracing::warn!("OCR engine is locked — backend_info() returning temporary fallback");
            // Fallback if engine is briefly locked during an OCR operation
            BackendInfo {
                name: "Unknown".to_string(),
                version: "0.0.0".to_string(),
                available: false,
                supported_languages: vec![],
                description: "OCR engine temporarily unavailable — try again".to_string(),
            }
        }
    }

    fn config(&self) -> OcrEngineConfig {
        OcrEngineConfig::default()
    }

    async fn run_ocr_on_page(
        &self,
        comic_id: i64,
        page_id: i64,
        page_number: u32,
        total_pages: u32,
    ) -> AppResult<OcrResult> {
        let engine = self.engine.lock().await;
        engine.reset_cancel();

        let image = load_page_image_by_id(page_id, engine.db()).await?;
        let result = engine
            .recognize_page(page_id, &image, comic_id, page_number)
            .await?;

        self.emit_progress(OcrProgressEvent {
            comic_id,
            page_id,
            page_number,
            total_pages,
            status: "completed".to_string(),
            blocks_found: result.blocks.len() as u32,
            processing_time_ms: result.processing_time_ms,
            error: None,
        });

        Ok(result)
    }

    async fn run_ocr_on_comic(&self, comic_id: i64) -> AppResult<OcrComicStats> {
        let engine = self.engine.lock().await;
        engine.reset_cancel();

        let pages = sqlx::query_as::<_, (i64, i64, Option<String>)>(
            "SELECT id, page_number, image_hash FROM pages WHERE comic_id = ? ORDER BY page_number",
        )
        .bind(comic_id)
        .fetch_all(engine.db())
        .await?;

        let total_pages = pages.len() as u32;
        let mut completed = 0i64;
        let mut total_blocks = 0i64;
        let mut total_confidence = 0.0f64;
        let mut total_ms = 0u64;

        for (page_id, page_number, _hash) in &pages {
            if engine.is_cancelled() {
                break;
            }

            match load_page_image_by_id(*page_id, engine.db()).await {
                Ok(image) => {
                    match engine
                        .recognize_page(*page_id, &image, comic_id, *page_number as u32)
                        .await
                    {
                        Ok(result) => {
                            completed += 1;
                            total_blocks += result.blocks.len() as i64;
                            total_confidence += result.average_confidence;
                            total_ms += result.processing_time_ms;

                            self.emit_progress(OcrProgressEvent {
                                comic_id,
                                page_id: *page_id,
                                page_number: *page_number as u32,
                                total_pages,
                                status: "completed".to_string(),
                                blocks_found: result.blocks.len() as u32,
                                processing_time_ms: result.processing_time_ms,
                                error: None,
                            });
                        }
                        Err(e) => {
                            tracing::warn!("OCR failed for page {}: {}", page_id, e);
                            self.emit_progress(OcrProgressEvent {
                                comic_id,
                                page_id: *page_id,
                                page_number: *page_number as u32,
                                total_pages,
                                status: "failed".to_string(),
                                blocks_found: 0,
                                processing_time_ms: 0,
                                error: Some(e.to_string()),
                            });
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to load page {} image: {}", page_id, e);
                }
            }
        }

        Ok(OcrComicStats {
            total_pages: total_pages as i64,
            completed_pages: completed,
            total_blocks,
            average_confidence: if completed > 0 {
                total_confidence / completed as f64
            } else {
                0.0
            },
            total_processing_time_ms: total_ms as i64,
        })
    }

    async fn get_page_results(&self, page_id: i64) -> AppResult<Option<OcrResult>> {
        self.engine.lock().await.get_page_results(page_id).await
    }

    async fn get_page_debug_info(
        &self,
        page_id: i64,
        page_number: u32,
    ) -> AppResult<Option<OcrDebugInfo>> {
        let result = self.engine.lock().await.get_page_results(page_id).await?;

        match result {
            Some(ocr_result) => Ok(Some(OcrDebugInfo {
                page_id,
                page_number,
                engine: ocr_result.engine,
                preprocessing_steps: vec!["grayscale".to_string(), "auto_contrast".to_string()],
                processing_time_ms: ocr_result.processing_time_ms,
                blocks_count: ocr_result.blocks.len() as u32,
                average_confidence: ocr_result.average_confidence,
                image_dimensions: (0, 0),
            })),
            None => Ok(None),
        }
    }

    async fn get_comic_stats(&self, comic_id: i64) -> AppResult<OcrComicStats> {
        self.engine.lock().await.get_comic_stats(comic_id).await
    }

    async fn get_page_regions(&self, page_id: i64) -> AppResult<Vec<OcrRegion>> {
        self.engine.lock().await.get_page_regions(page_id).await
    }

    async fn update_config(&self, config: PreprocessConfig) {
        self.engine.lock().await.set_preprocess_config(config);
    }

    fn cancel(&self) {
        if let Ok(engine) = self.engine.try_lock() {
            engine.cancel();
        }
    }

    fn supports_language(&self, lang: &str) -> bool {
        self.backend_info()
            .supported_languages
            .iter()
            .any(|l| l == lang)
    }
}

/// Load a page image by its database page ID.
/// Uses the cached/extracted page path from the comic's cache directory.
async fn load_page_image_by_id(page_id: i64, db: &SqlitePool) -> AppResult<DynamicImage> {
    // First get the comic_id and page_number to construct the cache path
    let page_info = sqlx::query_as::<_, (i64, i64, Option<String>)>(
        "SELECT comic_id, page_number, image_hash FROM pages WHERE id = ?",
    )
    .bind(page_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::InternalError(format!("Page {} not found", page_id)))?;

    let (comic_id, page_number, _hash) = page_info;

    // Try to load from the standard cache path (same pattern as ReaderService)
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
            .map_err(|e| AppError::OcrError(format!("Failed to load page image: {}", e)));
    }

    // Try other extensions
    for ext in &["png", "webp", "avif", "bmp", "jpeg"] {
        let alt_path = page_cache_dir.join(format!("{:04}.{}", page_number, ext));
        if alt_path.exists() {
            return image::open(&alt_path)
                .map_err(|e| AppError::OcrError(format!("Failed to load page image: {}", e)));
        }
    }

    Err(AppError::OcrError(format!(
        "Page image not found in cache for page_id={} (comic={}, page={})",
        page_id, comic_id, page_number
    )))
}
