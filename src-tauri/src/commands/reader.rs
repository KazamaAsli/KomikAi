use tauri::State;

use crate::error::AppResult;
use crate::models::*;
use crate::state::AppState;

#[tauri::command]
pub async fn get_pages_metadata(
    state: State<'_, AppState>,
    comic_id: i64,
) -> AppResult<Vec<PageMetaDTO>> {
    state.reader.get_pages_metadata(comic_id).await
}

#[tauri::command]
pub async fn get_page_image(
    state: State<'_, AppState>,
    comic_id: i64,
    page_number: u32,
) -> AppResult<String> {
    let path = state.reader.get_page_image(comic_id, page_number).await?;
    Ok(path.to_string_lossy().to_string())
}
