use tauri::State;

use crate::error::AppResult;
use crate::models::*;
use crate::state::AppState;

#[tauri::command]
pub async fn search_comics(
    state: State<'_, AppState>,
    request: SearchRequest,
) -> AppResult<SearchResult> {
    state
        .search
        .search(
            &request.query,
            request.limit.unwrap_or(20),
            request.offset.unwrap_or(0),
        )
        .await
}

#[tauri::command]
pub async fn get_settings(
    state: State<'_, AppState>,
) -> AppResult<std::collections::HashMap<String, String>> {
    state.settings.get_all().await
}

#[tauri::command]
pub async fn update_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> AppResult<()> {
    state.settings.set(&key, &value).await
}
