use tauri::State;

use crate::error::AppResult;
use crate::models::*;
use crate::state::AppState;

#[tauri::command]
pub async fn get_recent_history(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> AppResult<Vec<HistoryDTO>> {
    state.history.get_recent(limit.unwrap_or(20)).await
}

#[tauri::command]
pub async fn update_reading_progress(
    state: State<'_, AppState>,
    comic_id: i64,
    page_number: i64,
) -> AppResult<()> {
    state.history.update_progress(comic_id, page_number).await
}
