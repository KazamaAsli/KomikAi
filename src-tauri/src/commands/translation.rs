use tauri::State;

use crate::error::AppResult;
use crate::services::PageTranslation;
use crate::state::AppState;
use crate::translation::{PromptConfig, PromptStyle};

/// Translate a single text string
#[tauri::command]
pub async fn translate_text(
    state: State<'_, AppState>,
    text: String,
    source_lang: Option<String>,
    target_lang: Option<String>,
    prompt_style: Option<String>,
) -> AppResult<crate::translation::TranslationResponse> {
    let prompt_config = PromptConfig {
        style: match prompt_style.as_deref() {
            Some("literal") => PromptStyle::Literal,
            Some("concise") => PromptStyle::Concise,
            _ => PromptStyle::Natural,
        },
        ..Default::default()
    };

    state
        .translation
        .translate_text(
            text,
            source_lang.unwrap_or_else(|| "ja".to_string()),
            target_lang.unwrap_or_else(|| "en".to_string()),
            prompt_config,
        )
        .await
}

/// Translate all OCR blocks on a page
#[tauri::command]
pub async fn translate_page(
    state: State<'_, AppState>,
    page_id: i64,
    comic_id: Option<i64>,
) -> AppResult<u32> {
    state
        .translation
        .translate_page(
            page_id,
            comic_id.unwrap_or(0),
            "ja".to_string(),
            "en".to_string(),
            PromptConfig::default(),
        )
        .await
}

/// Translate all pages of a comic
#[tauri::command]
pub async fn translate_comic(state: State<'_, AppState>, comic_id: i64) -> AppResult<()> {
    state.translation.translate_comic(comic_id).await
}

/// Get translations for a page
#[tauri::command]
pub async fn get_page_translations(
    state: State<'_, AppState>,
    page_id: i64,
) -> AppResult<Vec<PageTranslation>> {
    state.translation.get_page_translations(page_id).await
}

/// Get translation queue status
#[tauri::command]
pub async fn get_translation_queue(
    state: State<'_, AppState>,
) -> AppResult<Vec<crate::translation::TranslationJob>> {
    state.translation.get_queue_status().await
}

/// Pause translation
#[tauri::command]
pub async fn pause_translation(state: State<'_, AppState>) -> AppResult<()> {
    state.translation.pause();
    Ok(())
}

/// Resume translation
#[tauri::command]
pub async fn resume_translation(state: State<'_, AppState>) -> AppResult<()> {
    state.translation.resume();
    Ok(())
}

/// Cancel all translations
#[tauri::command]
pub async fn cancel_translation(state: State<'_, AppState>) -> AppResult<()> {
    state
        .translation_cancel
        .store(true, std::sync::atomic::Ordering::SeqCst);
    state.translation.cancel();
    Ok(())
}

/// Get translation cache stats
#[tauri::command]
pub async fn get_translation_stats(
    state: State<'_, AppState>,
) -> AppResult<crate::services::TranslationStats> {
    state.translation.get_cache_stats().await
}

/// Clear translation cache
#[tauri::command]
pub async fn clear_translation_cache(state: State<'_, AppState>) -> AppResult<()> {
    state.translation.clear_cache().await
}

/// Update translation provider configuration
#[tauri::command]
pub async fn update_translation_provider(
    state: State<'_, AppState>,
    api_key: String,
    api_url: Option<String>,
    model: Option<String>,
) -> AppResult<()> {
    state
        .translation
        .update_provider(
            api_key,
            api_url.unwrap_or_else(|| "https://api.openai.com/v1/chat/completions".to_string()),
            model.unwrap_or_else(|| "gpt-4o-mini".to_string()),
        )
        .await;
    Ok(())
}
