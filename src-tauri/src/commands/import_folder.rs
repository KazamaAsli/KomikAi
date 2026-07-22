use std::sync::atomic::Ordering;

use tauri::{Emitter, State};

use crate::error::AppResult;
use crate::models::*;
use crate::state::AppState;

#[tauri::command]
pub async fn batch_import_folder(
    app_handle: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
    series_id: Option<i64>,
) -> AppResult<Vec<ComicDTO>> {
    let cancel_flag = state.import_engine_cancel.clone();
    cancel_flag.store(false, Ordering::SeqCst);

    let result = state
        .import_engine
        .batch_import_folder(app_handle.clone(), path, series_id, cancel_flag.clone())
        .await;

    match &result {
        Ok(comics) => {
            // Emit final progress
            let _ = app_handle.emit(
                "import:progress",
                &DetailedImportProgress {
                    comic_id: comics.first().map(|c| c.id),
                    source_path: String::new(),
                    total_pages: 0,
                    imported_pages: 0,
                    skipped_pages: 0,
                    corrupt_pages: 0,
                    current_file: String::new(),
                    status: ImportStatus::Complete,
                    elapsed_secs: 0.0,
                    estimated_remaining_secs: None,
                    file_hash: None,
                },
            );
        }
        Err(_) => {}
    }

    result
}

#[tauri::command]
pub async fn batch_import_cbz(
    app_handle: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
    series_id: Option<i64>,
) -> AppResult<Vec<ComicDTO>> {
    let cancel_flag = state.import_engine_cancel.clone();
    cancel_flag.store(false, Ordering::SeqCst);

    let result = state
        .import_engine
        .batch_import_cbz(app_handle.clone(), path, series_id, cancel_flag.clone())
        .await;

    match &result {
        Ok(comics) => {
            let _ = app_handle.emit(
                "import:progress",
                &DetailedImportProgress {
                    comic_id: comics.first().map(|c| c.id),
                    source_path: String::new(),
                    total_pages: 0,
                    imported_pages: 0,
                    skipped_pages: 0,
                    corrupt_pages: 0,
                    current_file: String::new(),
                    status: ImportStatus::Complete,
                    elapsed_secs: 0.0,
                    estimated_remaining_secs: None,
                    file_hash: None,
                },
            );
        }
        Err(_) => {}
    }

    result
}

#[tauri::command]
pub async fn cancel_import(state: State<'_, AppState>) -> AppResult<()> {
    state.import_engine_cancel.store(true, Ordering::SeqCst);
    state.import_engine.cancel_import();
    tracing::info!("Import cancelled via command");
    Ok(())
}

#[tauri::command]
pub async fn get_import_history(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> AppResult<Vec<ImportHistoryDTO>> {
    state
        .import_engine
        .get_import_history(limit.unwrap_or(20))
        .await
}
