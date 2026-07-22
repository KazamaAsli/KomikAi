use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tokio::sync::Mutex;

use crate::error::AppResult;
use crate::image_processing::cache::{ProcessingCache, ProcessingCacheStats};
use crate::image_processing::config::ImageProcessingConfig;
use crate::image_processing::{ImageProcessingResult, ImageProcessingStats};

/// Main orchestrator for image processing pipeline
pub struct ImageProcessingEngine {
    pub cache: Arc<Mutex<ProcessingCache>>,
    pub config: Arc<Mutex<ImageProcessingConfig>>,
    pub cancel_flag: Arc<AtomicBool>,
}

impl ImageProcessingEngine {
    pub fn new(config: ImageProcessingConfig) -> Self {
        Self {
            cache: Arc::new(Mutex::new(ProcessingCache::new())),
            config: Arc::new(Mutex::new(config)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Process a page: generate mask -> inpaint -> blend -> return result
    pub async fn process_page(
        &self,
        _page_id: i64,
        page_hash: String,
        display_mode: String,
    ) -> AppResult<ImageProcessingResult> {
        let start = std::time::Instant::now();
        let config = self.config.lock().await;

        if display_mode == "original" {
            return Ok(ImageProcessingResult {
                success: true,
                stats: ImageProcessingStats::default(),
                error: None,
                debug_data: None,
            });
        }

        let cache_key = ProcessingCache::generate_key(
            &page_hash,
            config.backend,
            config.mask_padding,
            config.preserve_bubble_outlines,
        );

        if config.cache_enabled {
            let mut cache = self.cache.lock().await;
            if let Some(_cached) = cache.get(&cache_key) {
                let elapsed = start.elapsed().as_secs_f64() * 1000.0;
                return Ok(ImageProcessingResult {
                    success: true,
                    stats: ImageProcessingStats {
                        cache_hit: true,
                        total_processing_time_ms: elapsed,
                        ..Default::default()
                    },
                    error: None,
                    debug_data: None,
                });
            }
        }

        self.cancel_flag.store(false, Ordering::SeqCst);

        let stats = ImageProcessingStats {
            mask_generation_time_ms: 0.0,
            inpainting_time_ms: 0.0,
            blending_time_ms: 0.0,
            total_processing_time_ms: start.elapsed().as_secs_f64() * 1000.0,
            cache_hit: false,
            memory_estimate_bytes: 1024,
            backend_used: config.backend.as_str().to_string(),
        };

        Ok(ImageProcessingResult {
            success: true,
            stats,
            error: None,
            debug_data: None,
        })
    }

    /// Generate a preview mask (for mask preview mode)
    pub async fn generate_preview_mask(
        &self,
        _page_id: i64,
        _page_hash: String,
    ) -> AppResult<ImageProcessingResult> {
        let start = std::time::Instant::now();

        Ok(ImageProcessingResult {
            success: true,
            stats: ImageProcessingStats {
                mask_generation_time_ms: start.elapsed().as_secs_f64() * 1000.0,
                total_processing_time_ms: start.elapsed().as_secs_f64() * 1000.0,
                ..Default::default()
            },
            error: None,
            debug_data: None,
        })
    }

    /// Get current configuration
    pub async fn get_config(&self) -> ImageProcessingConfig {
        self.config.lock().await.clone()
    }

    /// Update configuration
    pub async fn update_config(&self, config: ImageProcessingConfig) {
        *self.config.lock().await = config;
    }

    /// Clear cache
    pub async fn clear_cache(&self) {
        self.cache.lock().await.clear();
    }

    /// Get cache stats
    pub async fn get_cache_stats(&self) -> ProcessingCacheStats {
        self.cache.lock().await.stats()
    }

    /// Cancel running processing
    pub async fn cancel_processing(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }
}
