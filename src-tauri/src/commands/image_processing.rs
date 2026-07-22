use tauri::State;

use crate::error::AppResult;
use crate::image_processing::config::{ImageProcessingConfig, InpaintingBackend};
use crate::image_processing::ImageProcessingResult;
use crate::state::AppState;

/// Process a page image: generate mask, inpaint, and return result
#[tauri::command]
pub async fn process_page_image(
    state: State<'_, AppState>,
    page_id: i64,
    page_hash: String,
    display_mode: String,
) -> AppResult<ImageProcessingResult> {
    state
        .image_processing
        .process_page(page_id, page_hash, display_mode)
        .await
}

/// Generate mask image for a page without full processing (for preview)
#[tauri::command]
pub async fn generate_page_mask(
    state: State<'_, AppState>,
    page_id: i64,
    page_hash: String,
) -> AppResult<ImageProcessingResult> {
    state
        .image_processing
        .generate_preview_mask(page_id, page_hash)
        .await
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
