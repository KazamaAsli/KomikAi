use std::io::Read;

use tauri::State;

use crate::error::AppResult;
use crate::image_processing::config::{ImageProcessingConfig, InpaintingBackend};
use crate::image_processing::ImageProcessingResult;
use crate::overlay::OverlayRegion;
use crate::state::AppState;

/// Process a page image: load image from reader, get overlay regions, run pipeline
#[tauri::command]
pub async fn process_page_image(
    state: State<'_, AppState>,
    page_id: i64,
    page_number: i64,
    comic_id: i64,
    page_hash: String,
    display_mode: String,
) -> AppResult<ImageProcessingResult> {
    // If display mode is "original", no processing needed
    if display_mode == "original" {
        return Ok(ImageProcessingResult {
            success: true,
            stats: Default::default(),
            error: None,
            debug_data: None,
            processed_image_path: None,
        });
    }

    // 1. Get the page image path from reader service
    let image_path = state
        .reader
        .get_page_image(comic_id, page_number as u32)
        .await?;

    // 2. Load image bytes
    let mut file = std::fs::File::open(&image_path)?;
    let mut image_bytes = Vec::new();
    file.read_to_end(&mut image_bytes)?;

    // 3. Get overlay regions from database (OCR + translations)
    let regions: Vec<OverlayRegion> = get_page_regions(&state, page_id).await?;

    // 4. Run the processing pipeline
    let cache_dir = Some(std::path::Path::new(&state.config.library_cache_dir));
    let result = state
        .image_processing
        .process_page(
            image_bytes,
            page_hash,
            regions,
            display_mode.clone(),
            cache_dir,
        )
        .await?;

    Ok(ImageProcessingResult {
        success: result.success,
        stats: result.stats,
        error: result.error,
        debug_data: result.debug_data,
        processed_image_path: result.processed_image_path,
    })
}

/// Generate a preview mask for a page
#[tauri::command]
pub async fn generate_page_mask(
    state: State<'_, AppState>,
    page_id: i64,
    page_number: i64,
    comic_id: i64,
    _page_hash: String,
) -> AppResult<ImageProcessingResult> {
    // Load image
    let image_path = state
        .reader
        .get_page_image(comic_id, page_number as u32)
        .await?;

    let mut file = std::fs::File::open(&image_path)?;
    let mut image_bytes = Vec::new();
    file.read_to_end(&mut image_bytes)?;

    // Get regions
    let regions: Vec<OverlayRegion> = get_page_regions(&state, page_id).await?;

    state
        .image_processing
        .generate_preview_mask(image_bytes, regions)
        .await
}

/// Query database for OCR regions + translations for a page,
/// then convert to OverlayRegion format
async fn get_page_regions(state: &AppState, page_id: i64) -> AppResult<Vec<OverlayRegion>> {
    // Get OCR regions for this page
    let ocr_rows = sqlx::query_as::<_, OcrRegionRow>(
        r#"SELECT id, page_id, region_index, bbox_x, bbox_y, bbox_width, bbox_height,
                  original_text, confidence, source_language, ocr_engine_version
           FROM ocr_regions WHERE page_id = ? ORDER BY region_index"#,
    )
    .bind(page_id)
    .fetch_all(&state.db)
    .await?;

    if ocr_rows.is_empty() {
        return Ok(Vec::new());
    }

    // Get translations for all OCR region IDs
    let ocr_ids: Vec<i64> = ocr_rows.iter().map(|r| r.id).collect();

    // Build translation lookup map
    let mut translation_map: std::collections::HashMap<i64, (String, Option<f64>, bool)> =
        std::collections::HashMap::new();

    // Query translations for all OCR region IDs
    for ocr_id in &ocr_ids {
        let trans = sqlx::query_as::<_, TranslationRow>(
            r#"SELECT id, ocr_region_id, translated_text, target_language, model_used,
                      confidence, is_verified
               FROM translations WHERE ocr_region_id = ?"#,
        )
        .bind(ocr_id)
        .fetch_optional(&state.db)
        .await?;

        if let Some(t) = trans {
            translation_map.insert(*ocr_id, (t.translated_text, t.confidence, t.is_verified));
        }
    }

    // Convert to OverlayRegion
    let regions: Vec<OverlayRegion> = ocr_rows
        .into_iter()
        .map(|ocr| {
            let (translated_text, translation_confidence, is_verified) = translation_map
                .remove(&ocr.id)
                .unwrap_or((String::new(), None, false));

            OverlayRegion {
                region_id: ocr.id,
                region_index: ocr.region_index as u32,
                bubble_type: "speech".to_string(), // default bubble type
                bbox_x: ocr.bbox_x,
                bbox_y: ocr.bbox_y,
                bbox_width: ocr.bbox_width,
                bbox_height: ocr.bbox_height,
                rotation: 0.0,
                original_text: ocr.original_text,
                translated_text,
                ocr_confidence: ocr.confidence,
                translation_confidence,
                is_verified,
                layout: None,
            }
        })
        .collect();

    Ok(regions)
}

// Database row types
#[derive(Debug, sqlx::FromRow)]
#[allow(dead_code)]
struct OcrRegionRow {
    id: i64,
    page_id: i64,
    region_index: i64,
    bbox_x: f64,
    bbox_y: f64,
    bbox_width: f64,
    bbox_height: f64,
    original_text: String,
    confidence: Option<f64>,
    source_language: Option<String>,
    ocr_engine_version: String,
}

#[derive(Debug, sqlx::FromRow)]
#[allow(dead_code)]
struct TranslationRow {
    id: i64,
    ocr_region_id: i64,
    translated_text: String,
    target_language: String,
    model_used: String,
    confidence: Option<f64>,
    is_verified: bool,
}

/// Get current image processing configuration
#[tauri::command]
pub async fn get_image_processing_config(
    state: State<'_, AppState>,
) -> AppResult<ImageProcessingConfig> {
    Ok(state.image_processing.get_config().await)
}

/// Update image processing configuration
#[tauri::command]
pub async fn update_image_processing_config(
    state: State<'_, AppState>,
    config: ImageProcessingConfig,
) -> AppResult<()> {
    state.image_processing.update_config(config).await;
    Ok(())
}

/// Clear the image processing cache
#[tauri::command]
pub async fn clear_image_processing_cache(state: State<'_, AppState>) -> AppResult<()> {
    state.image_processing.clear_cache().await;
    Ok(())
}

/// Get image processing cache statistics
#[tauri::command]
pub async fn get_image_processing_cache_stats(
    state: State<'_, AppState>,
) -> AppResult<crate::image_processing::cache::ProcessingCacheStats> {
    Ok(state.image_processing.get_cache_stats().await)
}

/// Cancel any running processing task
#[tauri::command]
pub async fn cancel_image_processing(state: State<'_, AppState>) -> AppResult<()> {
    state.image_processing.cancel_processing().await;
    Ok(())
}

/// Get available inpainting backends
#[tauri::command]
pub async fn get_inpainting_backends() -> AppResult<Vec<String>> {
    Ok(vec![
        InpaintingBackend::FastInterpolation.as_str().to_string(),
        InpaintingBackend::PatchMatch.as_str().to_string(),
        InpaintingBackend::EdgeAware.as_str().to_string(),
    ])
}
