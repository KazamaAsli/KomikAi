use std::path::Path;

use tauri::{Emitter, State};

use crate::error::AppResult;
use crate::models::*;
use crate::state::AppState;

#[tauri::command]
pub async fn list_comics(
    state: State<'_, AppState>,
    series_id: Option<i64>,
    sort: Option<String>,
) -> AppResult<Vec<ComicDTO>> {
    state.library.list_comics(series_id, sort).await
}

#[tauri::command]
pub async fn get_comic(
    state: State<'_, AppState>,
    id: i64,
) -> AppResult<ComicDTO> {
    state.library.get_comic(id).await
}

#[tauri::command]
pub async fn import_comic(
    app_handle: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
    series_id: Option<i64>,
) -> AppResult<ComicDTO> {
    let comic = state.library.import_comic(Path::new(&path), series_id).await?;

    // Emit import progress event
    let _ = app_handle.emit("import:progress", &ImportProgress {
        completed: 1,
        total: 1,
        current_file: comic.title.clone(),
        status: ImportStatus::Complete,
    });

    Ok(comic)
}

#[tauri::command]
pub async fn delete_comic(
    state: State<'_, AppState>,
    id: i64,
) -> AppResult<()> {
    state.library.delete_comic(id).await
}

#[tauri::command]
pub async fn list_series(
    state: State<'_, AppState>,
) -> AppResult<Vec<Series>> {
    state.library.list_series().await
}

#[tauri::command]
pub async fn create_series(
    state: State<'_, AppState>,
    create: SeriesCreate,
) -> AppResult<Series> {
    state.library.create_series(create).await
}

#[tauri::command]
pub async fn get_series_comics(
    state: State<'_, AppState>,
    series_id: i64,
) -> AppResult<Vec<ComicDTO>> {
    state.library.get_series_comics(series_id).await
}
