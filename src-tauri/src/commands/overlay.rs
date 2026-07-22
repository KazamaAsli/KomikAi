use tauri::State;

use crate::error::AppResult;
use crate::overlay::cache::OverlayCacheStats;
use crate::overlay::config::OverlayConfig;
use crate::overlay::renderer::AggregatedOverlayData;
use crate::overlay::style::OverlayStyle;
use crate::overlay::OverlayRegion;
use crate::state::AppState;

/// Get complete overlay data for a page (combines bubbles + translations + OCR)
#[tauri::command]
pub async fn get_overlay_data(
    state: State<'_, AppState>,
    page_id: i64,
    page_width: i64,
    page_height: i64,
) -> AppResult<AggregatedOverlayData> {
    // Get bubble regions for this page
    let bubbles = state.bubble.get_page_bubbles(page_id).await?;

    // Get translations for this page
    let translations = state.translation.get_page_translations(page_id).await?;

    // Map translations to a lookup by block_id
    let translation_map: std::collections::HashMap<Option<i64>, &crate::services::PageTranslation> =
        translations.iter().map(|t| (t.block_id, t)).collect();

    // Get OCR blocks for this page
    let ocr_blocks: Vec<crate::ocr::backend::OcrBlock> =
        match state.ocr.get_page_results(page_id).await {
            Ok(Some(r)) => r.blocks,
            _ => vec![],
        };

    // Build overlay regions from bubbles + translations + OCR data
    let mut regions: Vec<OverlayRegion> = Vec::new();

    for bubble in &bubbles {
        // Find matching translation by bubble index
        let matching_translation = translation_map.get(&Some(bubble.bubble_index as i64));

        // Find matching OCR block by index
        let ocr_block = ocr_blocks
            .iter()
            .find(|b| b.block_index as i64 == bubble.bubble_index as i64);

        let original_text = ocr_block
            .map(|b| b.text.clone())
            .or_else(|| matching_translation.map(|t| t.source_text.clone()))
            .unwrap_or_default();

        let translated_text = matching_translation
            .map(|t| t.translated_text.clone())
            .unwrap_or_default();

        let bubble_type_str = match bubble.bubble_type {
            crate::bubble_detection::detector::BubbleType::Speech => "speech",
            crate::bubble_detection::detector::BubbleType::Thought => "thought",
            crate::bubble_detection::detector::BubbleType::Caption => "caption",
            crate::bubble_detection::detector::BubbleType::Narration => "narration",
            crate::bubble_detection::detector::BubbleType::Unknown => "unknown",
        };

        regions.push(OverlayRegion {
            region_id: bubble.bubble_index as i64,
            region_index: bubble.bubble_index,
            bubble_type: bubble_type_str.to_string(),
            bbox_x: bubble.bbox[0],
            bbox_y: bubble.bbox[1],
            bbox_width: bubble.bbox[2],
            bbox_height: bubble.bbox[3],
            rotation: 0.0,
            original_text,
            translated_text,
            ocr_confidence: ocr_block.map(|b| b.confidence),
            translation_confidence: matching_translation.and_then(|t| t.confidence),
            is_verified: false,
            layout: None,
        });
    }

    // If no bubbles found but translations exist, create regions from translation data directly
    if regions.is_empty() && !translations.is_empty() {
        for trans in &translations {
            // Use OCR blocks for positioning if available
            let ocr_block = ocr_blocks
                .iter()
                .find(|b| b.block_index as i64 == trans.block_id.unwrap_or(-1));

            if let Some(block) = ocr_block {
                regions.push(OverlayRegion {
                    region_id: trans.id,
                    region_index: block.block_index,
                    bubble_type: "unknown".to_string(),
                    bbox_x: block.bbox_x,
                    bbox_y: block.bbox_y,
                    bbox_width: block.bbox_width,
                    bbox_height: block.bbox_height,
                    rotation: block.rotation,
                    original_text: trans.source_text.clone(),
                    translated_text: trans.translated_text.clone(),
                    ocr_confidence: Some(block.confidence),
                    translation_confidence: trans.confidence,
                    is_verified: false,
                    layout: None,
                });
            }
        }
    }

    // Process through overlay renderer
    state
        .overlay
        .prepare_overlay_data(page_id, page_width, page_height, regions)
        .await
}

/// Get overlay configuration
#[tauri::command]
pub async fn get_overlay_config(state: State<'_, AppState>) -> AppResult<OverlayConfig> {
    Ok(state.overlay.get_config().await)
}

/// Update overlay configuration
#[tauri::command]
pub async fn update_overlay_config(
    state: State<'_, AppState>,
    config: OverlayConfig,
) -> AppResult<()> {
    state.overlay.update_config(config).await;
    Ok(())
}

/// Get overlay style
#[tauri::command]
pub async fn get_overlay_style(state: State<'_, AppState>) -> AppResult<OverlayStyle> {
    Ok(state.overlay.get_style().await)
}

/// Update overlay style
#[tauri::command]
pub async fn update_overlay_style(
    state: State<'_, AppState>,
    style: OverlayStyle,
) -> AppResult<()> {
    state.overlay.update_style(style).await;
    Ok(())
}

/// Get overlay cache statistics
#[tauri::command]
pub async fn get_overlay_cache_stats(state: State<'_, AppState>) -> AppResult<OverlayCacheStats> {
    Ok(state.overlay.get_cache_stats().await)
}

/// Clear overlay cache
#[tauri::command]
pub async fn clear_overlay_cache(state: State<'_, AppState>) -> AppResult<()> {
    state.overlay.clear_cache().await;
    Ok(())
}
