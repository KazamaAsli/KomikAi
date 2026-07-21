pub mod commands;
pub mod config;
pub mod db;
pub mod error;
pub mod infrastructure;
pub mod logging;
pub mod models;
pub mod services;
pub mod state;

use error::AppResult;
use state::AppState;

/// Run the Tauri application
pub async fn run() -> AppResult<()> {
    // Load configuration
    let app_config = config::AppConfig::load()?;

    // Initialize logging
    logging::init_logging(&app_config.logging, &app_config.log_dir)?;

    tracing::info!("Starting AI Comic Reader");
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
            // Library
            crate::commands::list_comics,
            crate::commands::get_comic,
            crate::commands::import_comic,
            crate::commands::delete_comic,
            crate::commands::list_series,
            crate::commands::create_series,
            crate::commands::get_series_comics,
            // Reader
            crate::commands::get_pages_metadata,
            crate::commands::get_page_image,
            // Bookmark
            crate::commands::get_bookmarks,
            crate::commands::add_bookmark,
            crate::commands::remove_bookmark,
            // History
            crate::commands::get_recent_history,
            crate::commands::update_reading_progress,
            // Search & Settings
            crate::commands::search_comics,
            crate::commands::get_settings,
            crate::commands::update_setting,
        ])
        .run(tauri::generate_context!())
        .expect("Error while running Tauri application");

    Ok(())
}
