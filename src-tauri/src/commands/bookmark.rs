use tauri::State;

use crate::error::AppResult;
use crate::models::*;
use crate::state::AppState;

#[tauri::command]
pub async fn get_bookmarks(
    state: State<'_, AppState>,
    comic_id: i64,
) -> AppResult<Vec<BookmarkDTO>> {
    state.bookmark.get_bookmarks(comic_id).await
}

#[tauri::command]
pub async fn get_all_bookmarks(state: State<'_, AppState>) -> AppResult<Vec<BookmarkDTO>> {
    state.bookmark.get_all_bookmarks().await
}

#[tauri::command]
pub async fn add_bookmark(
    state: State<'_, AppState>,
    create: BookmarkCreate,
) -> AppResult<Bookmark> {
    state.bookmark.add_bookmark(create).await
}

#[tauri::command]
pub async fn remove_bookmark(state: State<'_, AppState>, bookmark_id: i64) -> AppResult<()> {
    state.bookmark.remove_bookmark(bookmark_id).await
}
