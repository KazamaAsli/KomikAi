use tauri::State;

use crate::bubble_detection::DetectionConfig;
use crate::error::AppResult;
use crate::state::AppState;

/// Detect bubbles on a single page
#[tauri::command]
pub async fn detect_bubbles_on_page(
    state: State<'_, AppState>,
    page_id: i64,
    page_number: u32,
    comic_id: i64,
    total_pages: u32,
) -> AppResult<Vec<crate::bubble_detection::BubbleCandidate>> {
    if state
        .bubble_cancel
        .load(std::sync::atomic::Ordering::SeqCst)
    {
        return Err(crate::error::AppError::TaskCancelled);
    }
    state
        .bubble
        .detect_on_page(page_id, page_number, comic_id, total_pages)
        .await
}

/// Detect bubbles on all pages of a comic
#[tauri::command]
pub async fn detect_bubbles_on_comic(
    state: State<'_, AppState>,
    comic_id: i64,
) -> AppResult<crate::services::BubbleRunStats> {
    state.bubble.detect_on_comic(comic_id).await
}

/// Get bubble debug info for a page
#[tauri::command]
pub async fn get_bubble_debug(
    state: State<'_, AppState>,
    page_id: i64,
    page_number: u32,
) -> AppResult<Option<crate::services::BubbleDebugResult>> {
    state.bubble.get_debug_info(page_id, page_number).await
}

/// Get stored bubbles for a page
#[tauri::command]
pub async fn get_page_bubbles(
    state: State<'_, AppState>,
    page_id: i64,
) -> AppResult<Vec<crate::bubble_detection::BubbleCandidate>> {
    state.bubble.get_page_bubbles(page_id).await
}

/// Cancel bubble detection
#[tauri::command]
pub async fn cancel_bubble_detection(state: State<'_, AppState>) -> AppResult<()> {
    state
        .bubble_cancel
        .store(true, std::sync::atomic::Ordering::SeqCst);
    state.bubble.cancel();
    Ok(())
}

/// Update bubble detection configuration
#[tauri::command]
pub async fn update_bubble_config(
    state: State<'_, AppState>,
    config: DetectionConfig,
) -> AppResult<()> {
    state.bubble.update_config(config).await;
    Ok(())
}
