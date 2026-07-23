pub mod batch_processing;
pub mod bubble_detection;
pub mod commands;
pub mod config;
pub mod db;
pub mod error;
pub mod image_processing;
pub mod infrastructure;
pub mod logging;
pub mod models;
pub mod ocr;
pub mod overlay;
pub mod services;
pub mod state;
pub mod translation;

use error::AppResult;
use state::AppState;

/// Run the Tauri application
pub async fn run() -> AppResult<()> {
    // Load configuration
    let app_config = config::AppConfig::load()?;

    // Initialize logging
    logging::init_logging(&app_config.logging, &app_config.log_dir)?;

    tracing::info!(
        "Starting Komik AI v{} — Read Smarter with AI",
        env!("CARGO_PKG_VERSION")
    );
    tracing::debug!("Config: {:?}", app_config);

    // Initialize application state
    let app_state = AppState::new(app_config.clone()).await?;

    tracing::info!("Database initialized");

    // Build and run Tauri application
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(app_state)
        .setup(|_app| {
            tracing::info!("Tauri application setup complete");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Image Processing
            crate::commands::process_page_image,
            crate::commands::generate_page_mask,
            crate::commands::get_image_processing_config,
            crate::commands::update_image_processing_config,
            crate::commands::clear_image_processing_cache,
            crate::commands::get_image_processing_cache_stats,
            crate::commands::cancel_image_processing,
            crate::commands::get_inpainting_backends,
            // Overlay
            crate::commands::get_overlay_data,
            crate::commands::get_overlay_config,
            crate::commands::update_overlay_config,
            crate::commands::get_overlay_style,
            crate::commands::update_overlay_style,
            crate::commands::get_overlay_cache_stats,
            crate::commands::clear_overlay_cache,
            // Library
            crate::commands::list_comics,
            crate::commands::get_comic,
            crate::commands::import_comic,
            crate::commands::delete_comic,
            crate::commands::list_series,
            crate::commands::create_series,
            crate::commands::get_series_comics,
            crate::commands::scan_library_folder,
            crate::commands::rescan_library_folder,
            crate::commands::toggle_favorite,
            crate::commands::update_comic_metadata,
            // Reader
            crate::commands::get_pages_metadata,
            crate::commands::get_page_image,
            // Bookmark
            crate::commands::get_bookmarks,
            crate::commands::get_all_bookmarks,
            crate::commands::add_bookmark,
            crate::commands::remove_bookmark,
            // History
            crate::commands::get_recent_history,
            crate::commands::update_reading_progress,
            // Cache
            crate::commands::cleanup_cache,
            // Import Engine
            crate::commands::batch_import_folder,
            crate::commands::batch_import_cbz,
            crate::commands::cancel_import,
            crate::commands::get_import_history,
            // OCR Engine
            crate::commands::run_ocr_on_page,
            crate::commands::run_ocr_on_comic,
            crate::commands::get_ocr_results,
            crate::commands::get_ocr_debug,
            crate::commands::get_ocr_comic_stats,
            crate::commands::cancel_ocr,
            crate::commands::update_ocr_config,
            crate::commands::get_ocr_backend_info,
            // Bubble Detection Engine
            crate::commands::detect_bubbles_on_page,
            crate::commands::detect_bubbles_on_comic,
            crate::commands::get_bubble_debug,
            crate::commands::get_page_bubbles,
            crate::commands::cancel_bubble_detection,
            crate::commands::update_bubble_config,
            // Translation Engine
            crate::commands::translate_text,
            crate::commands::translate_page,
            crate::commands::translate_comic,
            crate::commands::get_page_translations,
            crate::commands::get_translation_queue,
            crate::commands::pause_translation,
            crate::commands::resume_translation,
            crate::commands::cancel_translation,
            crate::commands::get_translation_stats,
            crate::commands::clear_translation_cache,
            crate::commands::update_translation_provider,
            // Batch Processing Queue
            crate::commands::get_queue_info,
            crate::commands::list_queue_jobs,
            crate::commands::add_batch_job,
            crate::commands::start_batch_queue,
            crate::commands::pause_batch_queue,
            crate::commands::resume_batch_queue,
            crate::commands::cancel_batch_job,
            crate::commands::retry_batch_job,
            crate::commands::clear_finished_jobs,
            crate::commands::get_batch_job_logs,
            crate::commands::get_batch_job_types,
            // Search & Settings
            crate::commands::search_comics,
            crate::commands::get_settings,
            crate::commands::update_setting,
        ])
        .run(tauri::generate_context!())
        .expect("Error while running Tauri application");

    Ok(())
}
