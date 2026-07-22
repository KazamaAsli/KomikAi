use crate::error::AppResult;
use crate::ocr::preprocess::PreprocessConfig;
use crate::state::AppState;
use tauri::State;

/// Run OCR on a single page
#[tauri::command]
pub async fn run_ocr_on_page(
    state: State<'_, AppState>,
    comic_id: i64,
    page_id: i64,
    page_number: u32,
    total_pages: u32,
) -> AppResult<crate::ocr::OcrResult> {
    if state.ocr_cancel.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(crate::error::AppError::TaskCancelled);
    }

    state
        .ocr
        .run_ocr_on_page(comic_id, page_id, page_number, total_pages)
        .await
}

/// Run OCR on all pages of a comic (background)
#[tauri::command]
pub async fn run_ocr_on_comic(
    state: State<'_, AppState>,
    comic_id: i64,
) -> AppResult<crate::ocr::OcrComicStats> {
    state.ocr.run_ocr_on_comic(comic_id).await
}

/// Get stored OCR results for a page
#[tauri::command]
pub async fn get_ocr_results(
    state: State<'_, AppState>,
    page_id: i64,
) -> AppResult<Option<crate::ocr::OcrResult>> {
    state.ocr.get_page_results(page_id).await
}

/// Get OCR debug info
#[tauri::command]
pub async fn get_ocr_debug(
    state: State<'_, AppState>,
    page_id: i64,
    page_number: u32,
) -> AppResult<Option<crate::services::OcrDebugInfo>> {
    state.ocr.get_page_debug_info(page_id, page_number).await
}

/// Get OCR statistics for a comic
#[tauri::command]
pub async fn get_ocr_comic_stats(
    state: State<'_, AppState>,
    comic_id: i64,
) -> AppResult<crate::ocr::OcrComicStats> {
    state.ocr.get_comic_stats(comic_id).await
}

/// Cancel all in-progress OCR operations
#[tauri::command]
pub async fn cancel_ocr(state: State<'_, AppState>) -> AppResult<()> {
    state
        .ocr_cancel
        .store(true, std::sync::atomic::Ordering::SeqCst);
    state.ocr.cancel();
    Ok(())
}

/// Update OCR preprocessing configuration
#[tauri::command]
pub async fn update_ocr_config(
    state: State<'_, AppState>,
    config: PreprocessConfig,
) -> AppResult<()> {
    state.ocr.update_config(config).await;
    Ok(())
}

/// Get OCR backend information
#[tauri::command]
pub async fn get_ocr_backend_info(
    state: State<'_, AppState>,
) -> AppResult<crate::ocr::BackendInfo> {
    Ok(state.ocr.backend_info())
}
