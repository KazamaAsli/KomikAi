use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use image::DynamicImage;
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};
use crate::image_processing::blending::BlendingEngine;
use crate::image_processing::cache::{ProcessingCache, ProcessingCacheStats};
use crate::image_processing::config::ImageProcessingConfig;
use crate::image_processing::inpainting::InpaintingEngine;
use crate::image_processing::mask_generator::MaskGenerator;
use crate::image_processing::preprocessing::Preprocessor;
use crate::image_processing::{ImageProcessingResult, ImageProcessingStats};
use crate::overlay::OverlayRegion;

/// Processed image data returned from the pipeline
#[derive(Debug, Clone)]
pub struct ProcessedImageData {
    pub image_bytes: Vec<u8>,
    pub format: String,
    pub stats: ImageProcessingStats,
}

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

    /// Process a page image through the full pipeline:
    /// 1. Load image → 2. Generate mask → 3. Inpaint → 4. Blend → 5. Encode result
    pub async fn process_image_data(
        &self,
        image_bytes: Vec<u8>,
        regions: &[OverlayRegion],
        page_hash: &str,
    ) -> AppResult<ProcessedImageData> {
        let start = std::time::Instant::now();
        let config = self.config.lock().await.clone();

        if !config.enabled {
            return Ok(ProcessedImageData {
                stats: ImageProcessingStats {
                    total_processing_time_ms: start.elapsed().as_secs_f64() * 1000.0,
                    backend_used: "none".to_string(),
                    ..Default::default()
                },
                image_bytes,
                format: "passthrough".to_string(),
            });
        }

        // Cancel check
        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        // --- Step 1: Decode image ---
        let mask_start = std::time::Instant::now();
        let img = image::load_from_memory(&image_bytes)
            .map_err(|e| AppError::InternalError(format!("Failed to decode image: {}", e)))?;

        let (orig_w, orig_h) = (img.width(), img.height());

        // Optional: downscale for processing
        let (processed_img, scale_factor) = if config.max_processing_dimension > 0 {
            Preprocessor::prepare(&img, config.max_processing_dimension)
        } else {
            (img.clone(), 1.0)
        };

        // --- Step 2: Generate mask ---
        let mask = if config.preserve_bubble_outlines {
            MaskGenerator::generate_mask_preserve_outlines(
                regions,
                processed_img.width(),
                processed_img.height(),
                config.mask_padding,
                2, // outline_width
            )
        } else {
            MaskGenerator::generate_mask(
                regions,
                processed_img.width(),
                processed_img.height(),
                config.mask_padding,
            )
        };

        // Optional: feather mask edges
        let final_mask = if config.mask_feather > 0 {
            MaskGenerator::feather_mask(&mask, config.mask_feather)
        } else {
            mask
        };

        // Cancel check
        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        let mask_time = mask_start.elapsed().as_secs_f64() * 1000.0;

        // --- Step 3: Inpaint ---
        let inpaint_start = std::time::Instant::now();
        let inpainted = InpaintingEngine::inpaint(&processed_img, &final_mask, config.backend);
        let inpaint_time = inpaint_start.elapsed().as_secs_f64() * 1000.0;

        // Cancel check
        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        // --- Step 4: Blend ---
        let blend_start = std::time::Instant::now();
        let blended = BlendingEngine::blend(
            &processed_img.to_rgba8(),
            &inpainted.to_rgba8(),
            &final_mask,
            config.edge_smoothing_radius,
        );

        // Scale back if we downscaled
        let final_img = if scale_factor < 1.0 {
            blended.resize_exact(orig_w, orig_h, image::imageops::FilterType::Lanczos3)
        } else {
            blended
        };

        let blend_time = blend_start.elapsed().as_secs_f64() * 1000.0;

        // Cancel check
        if self.cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::TaskCancelled);
        }

        // --- Step 5: Encode result ---
        let encode_start = std::time::Instant::now();
        let mut output = Vec::new();
        final_img
            .write_to(&mut Cursor::new(&mut output), image::ImageFormat::Jpeg)
            .map_err(|e| {
                AppError::InternalError(format!("Failed to encode processed image: {}", e))
            })?;
        let _encode_time = encode_start.elapsed().as_secs_f64() * 1000.0;

        let total_time = start.elapsed().as_secs_f64() * 1000.0;

        let stats = ImageProcessingStats {
            mask_generation_time_ms: mask_time,
            inpainting_time_ms: inpaint_time,
            blending_time_ms: blend_time,
            total_processing_time_ms: total_time,
            cache_hit: false,
            memory_estimate_bytes: output.len() as u64,
            backend_used: config.backend.as_str().to_string(),
        };

        // Cache the result
        let cache_key = ProcessingCache::generate_key(
            page_hash,
            config.backend,
            config.mask_padding,
            config.preserve_bubble_outlines,
        );

        if config.cache_enabled {
            let cached_image_data = crate::image_processing::ProcessedPage {
                image_data: output.clone(),
                format: "jpg".to_string(),
                stats: stats.clone(),
            };
            let mut cache = self.cache.lock().await;
            cache.insert(cache_key, cached_image_data);
        }

        Ok(ProcessedImageData {
            image_bytes: output,
            format: "jpg".to_string(),
            stats,
        })
    }

    /// Process a page: load image from bytes, run pipeline, return result
    /// Optionally saves the processed image to a cache directory
    pub async fn process_page(
        &self,
        image_bytes: Vec<u8>,
        page_hash: String,
        regions: Vec<OverlayRegion>,
        display_mode: String,
        cache_dir: Option<&std::path::Path>,
    ) -> AppResult<ImageProcessingResult> {
        let start = std::time::Instant::now();

        // If display mode is "original" or "overlay", no inpainting needed
        if display_mode == "original" || display_mode == "overlay" {
            return Ok(ImageProcessingResult {
                success: true,
                stats: ImageProcessingStats {
                    total_processing_time_ms: start.elapsed().as_secs_f64() * 1000.0,
                    ..Default::default()
                },
                error: None,
                debug_data: None,
                processed_image_path: None,
            });
        }

        // Check cache first
        let config = self.config.lock().await.clone();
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
                    processed_image_path: None,
                });
            }
        }

        self.cancel_flag.store(false, Ordering::SeqCst);

        // Run the actual processing pipeline
        let result = self
            .process_image_data(image_bytes, &regions, &page_hash)
            .await;

        match result {
            Ok(data) => {
                // Cache was handled inside process_image_data
                // Save to disk if cache_dir is provided
                let processed_image_path = if let Some(dir) = cache_dir {
                    let output_dir = dir.join("processed");
                    let _ = std::fs::create_dir_all(&output_dir);
                    let output_path = output_dir.join(format!("{}.jpg", page_hash));
                    if std::fs::write(&output_path, &data.image_bytes).is_ok() {
                        Some(output_path.to_string_lossy().to_string())
                    } else {
                        None
                    }
                } else {
                    None
                };

                Ok(ImageProcessingResult {
                    success: true,
                    stats: data.stats,
                    error: None,
                    debug_data: None,
                    processed_image_path,
                })
            }
            Err(e) => {
                let elapsed = start.elapsed().as_secs_f64() * 1000.0;
                Ok(ImageProcessingResult {
                    success: false,
                    stats: ImageProcessingStats {
                        total_processing_time_ms: elapsed,
                        ..Default::default()
                    },
                    error: Some(e.to_string()),
                    debug_data: None,
                    processed_image_path: None,
                })
            }
        }
    }

    /// Generate a preview mask (for mask preview mode)
    pub async fn generate_preview_mask(
        &self,
        image_bytes: Vec<u8>,
        regions: Vec<OverlayRegion>,
    ) -> AppResult<ImageProcessingResult> {
        let start = std::time::Instant::now();

        let img = match image::load_from_memory(&image_bytes) {
            Ok(img) => img,
            Err(e) => {
                return Ok(ImageProcessingResult {
                    success: false,
                    stats: ImageProcessingStats {
                        total_processing_time_ms: start.elapsed().as_secs_f64() * 1000.0,
                        ..Default::default()
                    },
                    error: Some(format!("Failed to decode image: {}", e)),
                    debug_data: None,
                    processed_image_path: None,
                });
            }
        };

        let mask_start = std::time::Instant::now();
        let mask = MaskGenerator::generate_mask(&regions, img.width(), img.height(), 2);
        let mask_time = mask_start.elapsed().as_secs_f64() * 1000.0;

        let mask_rgba = MaskGenerator::mask_to_rgba(&mask);

        let mut output = Vec::new();
        let _ = DynamicImage::ImageRgba8(mask_rgba)
            .write_to(&mut Cursor::new(&mut output), image::ImageFormat::Png);

        let total_time = start.elapsed().as_secs_f64() * 1000.0;

        Ok(ImageProcessingResult {
            success: true,
            stats: ImageProcessingStats {
                mask_generation_time_ms: mask_time,
                total_processing_time_ms: total_time,
                memory_estimate_bytes: output.len() as u64,
                ..Default::default()
            },
            error: None,
            debug_data: None,
            processed_image_path: None,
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
