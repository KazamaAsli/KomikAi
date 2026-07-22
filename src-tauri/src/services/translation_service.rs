use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use sqlx::SqlitePool;
use tauri::Emitter;
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};
use crate::ocr::backend::OcrBlock;
use crate::translation::{
    MockTranslationProvider, OpenAiConfig, OpenAiProvider, PromptConfig, PromptTemplates,
    TextBlock, TranslationCache, TranslationCacheKey, TranslationJob, TranslationPipeline,
    TranslationProvider, TranslationQueue, TranslationResponse,
};

/// Progress event for translation
#[derive(Debug, Clone, serde::Serialize)]
pub struct TranslationProgressEvent {
    pub job_id: u64,
    pub page_id: i64,
    pub block_id: u32,
    pub status: String,
    pub blocks_completed: u32,
    pub blocks_total: u32,
    pub progress_percent: f64,
    pub error: Option<String>,
}

/// Translation service stats
#[derive(Debug, Clone, serde::Serialize)]
pub struct TranslationStats {
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub hit_rate: f64,
    pub queue_length: usize,
}

/// High-level Translation service trait
#[async_trait::async_trait]
pub trait TranslationService: Send + Sync {
    /// Translate a single text block
    async fn translate_text(
        &self,
        text: String,
        source_lang: String,
        target_lang: String,
        prompt_config: PromptConfig,
    ) -> AppResult<TranslationResponse>;

    /// Translate all OCR blocks on a page
    async fn translate_page(
        &self,
        page_id: i64,
        comic_id: i64,
        source_lang: String,
        target_lang: String,
        prompt_config: PromptConfig,
    ) -> AppResult<u32>;

    /// Translate an entire comic
    async fn translate_comic(&self, comic_id: i64) -> AppResult<()>;

    /// Get translation queue status
    async fn get_queue_status(&self) -> AppResult<Vec<TranslationJob>>;

    /// Get translation for a page
    async fn get_page_translations(&self, page_id: i64) -> AppResult<Vec<PageTranslation>>;

    /// Pause translation
    fn pause(&self);

    /// Resume translation
    fn resume(&self);

    /// Cancel all translations
    fn cancel(&self);

    /// Get cache statistics
    async fn get_cache_stats(&self) -> AppResult<TranslationStats>;

    /// Clear translation cache
    async fn clear_cache(&self) -> AppResult<()>;

    /// Update provider configuration
    async fn update_provider(&self, api_key: String, api_url: String, model: String);
}

/// A stored translation for a page
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct PageTranslation {
    pub id: i64,
    pub page_id: i64,
    pub block_source: String,
    pub block_id: Option<i64>,
    pub source_text: String,
    pub translated_text: String,
    pub source_lang: String,
    pub target_lang: String,
    pub provider: String,
    pub confidence: Option<f64>,
}

/// Translation Service Implementation
pub struct TranslationServiceImpl {
    db: SqlitePool,
    provider: Arc<Mutex<Box<dyn TranslationProvider>>>,
    pipeline: Arc<Mutex<TranslationPipeline>>,
    cache: Arc<Mutex<TranslationCache>>,
    queue: Arc<TranslationQueue>,
    cancel_flag: Arc<AtomicBool>,
    app_handle: Option<tauri::AppHandle>,
}

impl TranslationServiceImpl {
    pub fn new(db: SqlitePool) -> Self {
        Self {
            db,
            provider: Arc::new(Mutex::new(Box::new(MockTranslationProvider::new()))),
            pipeline: Arc::new(Mutex::new(TranslationPipeline::default())),
            cache: Arc::new(Mutex::new(TranslationCache::default())),
            queue: Arc::new(TranslationQueue::default()),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            app_handle: None,
        }
    }

    pub fn set_app_handle(&mut self, handle: tauri::AppHandle) {
        self.app_handle = Some(handle);
    }

    fn emit_progress(&self, event: TranslationProgressEvent) {
        if let Some(handle) = &self.app_handle {
            let _ = handle.emit("translation:progress", event);
        }
    }

    /// Get OCR blocks for a page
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
            .await?;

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
}

#[async_trait::async_trait]
impl TranslationService for TranslationServiceImpl {
    async fn translate_text(
        &self,
        text: String,
        source_lang: String,
        target_lang: String,
        prompt_config: PromptConfig,
    ) -> AppResult<TranslationResponse> {
        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        let request = crate::translation::provider::TranslateRequest {
            text,
            source_lang,
            target_lang,
            context: None,
            preserve_names: prompt_config.preserve_names,
            preserve_terms: prompt_config.preserve_terms.clone(),
        };

        let prompt = PromptTemplates::build(&prompt_config);
        let provider = self.provider.lock().await;
        provider.translate(&request, &prompt).await
    }

    async fn translate_page(
        &self,
        page_id: i64,
        comic_id: i64,
        source_lang: String,
        target_lang: String,
        prompt_config: PromptConfig,
    ) -> AppResult<u32> {
        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        // Get OCR blocks for this page
        let ocr_blocks = self.get_ocr_blocks(page_id).await?;
        let total_blocks = ocr_blocks.len() as u32;

        if ocr_blocks.is_empty() {
            return Ok(0);
        }

        // Create job in queue
        let job_id = self
            .queue
            .create_job(
                comic_id,
                vec![],
                source_lang.clone(),
                target_lang.clone(),
                total_blocks,
            )
            .await;

        // Build text blocks from OCR
        let text_blocks: Vec<TextBlock> = ocr_blocks
            .iter()
            .enumerate()
            .map(|(i, block)| TextBlock {
                block_id: block.block_index,
                source_text: block.text.clone(),
                source_lang: source_lang.clone(),
                target_lang: target_lang.clone(),
                context: Some(format!("Page {}", page_id)),
                bubble_type: None,
                page_number: 0,
                block_order: i as u32,
            })
            .collect();

        // Normalize and merge blocks
        let pipeline = self.pipeline.lock().await;
        let normalized: Vec<TextBlock> = text_blocks
            .into_iter()
            .map(|b| TextBlock {
                source_text: pipeline.normalize_text(&b.source_text),
                ..b
            })
            .collect();

        let merged = pipeline.merge_blocks(normalized);
        let prompt = PromptTemplates::build(&prompt_config);

        let provider = self.provider.lock().await;
        let provider_info = provider.info();
        let mut translated_count = 0u32;

        for group in &merged {
            if self.cancel_flag.load(Ordering::SeqCst) {
                break;
            }

            // Check cache first
            let cache_key = TranslationCacheKey::new(
                &format!("page:{}", page_id),
                &group.combined_text,
                &prompt,
                &target_lang,
                &provider_info.name,
                &provider_info.model,
            );

            let translation = {
                let mut cache = self.cache.lock().await;
                if let Some(cached) = cache.get(&cache_key) {
                    Some(cached.clone())
                } else {
                    None
                }
            };

            let result = match translation {
                Some(cached) => {
                    tracing::debug!("Translation cache hit for page {}", page_id);
                    cached
                }
                None => {
                    tracing::info!(
                        "Translation request: {} chars to {}",
                        group.combined_text.len(),
                        provider_info.name
                    );
                    let request = crate::translation::provider::TranslateRequest {
                        text: group.combined_text.clone(),
                        source_lang: source_lang.clone(),
                        target_lang: target_lang.clone(),
                        context: group.context.clone(),
                        preserve_names: prompt_config.preserve_names,
                        preserve_terms: prompt_config.preserve_terms.clone(),
                    };

                    let response = provider.translate(&request, &prompt).await?;

                    // Cache the result
                    let mut cache = self.cache.lock().await;
                    cache.insert(cache_key, response.clone());

                    response
                }
            };

            // Split merged result and store individually
            let results = pipeline.split_result(group, &result.translated_text);

            for tr in &results {
                // Validate
                if let Err(e) = pipeline.validate_translation(&tr.source_text, &tr.translated_text)
                {
                    tracing::warn!(
                        "Translation validation failed for block {}: {}",
                        tr.block_id,
                        e
                    );
                }

                // Store in database
                let _ = sqlx::query(
                    r#"INSERT INTO translations (page_id, block_source, block_id, source_text,
                       translated_text, source_lang, target_lang, provider, model, confidence)
                       VALUES (?, 'ocr', ?, ?, ?, ?, ?, ?, ?, ?)"#,
                )
                .bind(page_id)
                .bind(tr.block_id as i64)
                .bind(&tr.source_text)
                .bind(&tr.translated_text)
                .bind(&source_lang)
                .bind(&target_lang)
                .bind(&result.provider)
                .bind(&result.model)
                .bind(result.confidence)
                .execute(&self.db)
                .await;

                translated_count += 1;

                self.emit_progress(TranslationProgressEvent {
                    job_id,
                    page_id,
                    block_id: tr.block_id,
                    status: "completed".to_string(),
                    blocks_completed: translated_count,
                    blocks_total: total_blocks,
                    progress_percent: translated_count as f64 / total_blocks as f64 * 100.0,
                    error: None,
                });
            }
        }

        // Mark job as completed
        self.queue
            .update_progress(
                job_id,
                translated_count,
                crate::translation::queue::JobStatus::Completed,
            )
            .await;

        Ok(translated_count)
    }

    async fn translate_comic(&self, comic_id: i64) -> AppResult<()> {
        self.cancel_flag.store(false, Ordering::SeqCst);
        self.queue.reset_cancel();

        let pages = sqlx::query_as::<_, (i64, i64)>(
            "SELECT id, page_number FROM pages WHERE comic_id = ? ORDER BY page_number",
        )
        .bind(comic_id)
        .fetch_all(&self.db)
        .await?;

        let total_pages = pages.len();
        for (idx, (page_id, _page_number)) in pages.iter().enumerate() {
            if self.cancel_flag.load(Ordering::SeqCst) || self.queue.is_cancelled() {
                break;
            }

            // Wait if paused
            if self.queue.wait_if_paused().await {
                break;
            }

            match self
                .translate_page(
                    *page_id,
                    comic_id,
                    "ja".to_string(),
                    "en".to_string(),
                    PromptConfig::default(),
                )
                .await
            {
                Ok(count) => tracing::info!("Translated page {}: {} blocks", page_id, count),
                Err(e) => tracing::warn!("Failed to translate page {}: {}", page_id, e),
            }

            // Notify progress
            self.emit_progress(TranslationProgressEvent {
                job_id: 0,
                page_id: *page_id,
                block_id: 0,
                status: "page_completed".to_string(),
                blocks_completed: (idx + 1) as u32,
                blocks_total: total_pages as u32,
                progress_percent: (idx + 1) as f64 / total_pages as f64 * 100.0,
                error: None,
            });
        }

        Ok(())
    }

    async fn get_queue_status(&self) -> AppResult<Vec<TranslationJob>> {
        Ok(self.queue.get_jobs().await)
    }

    async fn get_page_translations(&self, page_id: i64) -> AppResult<Vec<PageTranslation>> {
        let rows = sqlx::query_as::<_, PageTranslation>(
            "SELECT id, page_id, block_source, block_id, source_text, translated_text, source_lang, target_lang, provider, confidence
             FROM translations WHERE page_id = ? ORDER BY id"
        )
        .bind(page_id)
        .fetch_all(&self.db)
        .await?;

        Ok(rows)
    }

    fn pause(&self) {
        self.queue.pause();
    }

    fn resume(&self) {
        self.queue.resume();
    }

    fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.queue.cancel_all();
    }

    async fn get_cache_stats(&self) -> AppResult<TranslationStats> {
        let cache = self.cache.lock().await;
        let stats = cache.stats();
        let jobs = self.queue.get_jobs().await;

        Ok(TranslationStats {
            cache_hits: stats.hits,
            cache_misses: stats.misses,
            hit_rate: stats.hit_rate,
            queue_length: jobs.len(),
        })
    }

    async fn clear_cache(&self) -> AppResult<()> {
        let mut cache = self.cache.lock().await;
        cache.clear();

        sqlx::query("DELETE FROM translation_cache")
            .execute(&self.db)
            .await?;

        Ok(())
    }

    async fn update_provider(&self, api_key: String, api_url: String, model: String) {
        let config = OpenAiConfig {
            api_key,
            api_url,
            model,
            ..Default::default()
        };
        let mut provider = self.provider.lock().await;
        *provider = Box::new(OpenAiProvider::new(config));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_translate_text_mock() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        let service = TranslationServiceImpl::new(pool);
        let result = service
            .translate_text(
                "こんにちは".to_string(),
                "ja".to_string(),
                "en".to_string(),
                PromptConfig::default(),
            )
            .await
            .unwrap();

        assert!(result.translated_text.contains("こんにちは"));
        assert!(result.translated_text.contains("JA→EN"));
    }

    #[tokio::test]
    async fn test_cache_stats() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        let service = TranslationServiceImpl::new(pool);
        let stats = service.get_cache_stats().await.unwrap();
        assert_eq!(stats.cache_hits, 0);
        assert_eq!(stats.cache_misses, 0);
    }
}
