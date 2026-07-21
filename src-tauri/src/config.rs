use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::error::AppResult;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Application data directory
    pub app_data_dir: PathBuf,

    /// Database path
    pub database_path: PathBuf,

    /// Library cache directory (extracted pages)
    pub library_cache_dir: PathBuf,

    /// OCR cache directory (preprocessed images, OCR JSON dumps)
    pub ocr_cache_dir: PathBuf,

    /// Log directory
    pub log_dir: PathBuf,

    /// Database settings
    pub database: DatabaseConfig,

    /// Logging settings
    pub logging: LoggingConfig,

    /// Reader settings
    pub reader: ReaderConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Enable WAL mode
    pub wal_mode: bool,
    /// Cache size in KB (negative = KB, positive = pages)
    pub cache_size_kb: i32,
    /// Busy timeout in ms
    pub busy_timeout_ms: u32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            wal_mode: true,
            cache_size_kb: -64000, // 64MB
            busy_timeout_ms: 5000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level: "trace", "debug", "info", "warn", "error"
    pub level: String,
    /// Max log file size in MB before rotation
    pub max_file_size_mb: u32,
    /// Max number of rotated log files to keep
    pub max_files: u32,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            max_file_size_mb: 10,
            max_files: 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReaderConfig {
    /// Default zoom mode
    pub default_zoom_mode: String, // "fit-width", "fit-height", "actual"
    /// Translation display mode
    pub translation_display_mode: String, // "overlay", "side-panel", "dual"
}

impl Default for ReaderConfig {
    fn default() -> Self {
        Self {
            default_zoom_mode: "fit-width".to_string(),
            translation_display_mode: "overlay".to_string(),
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        let app_data_dir = directories::ProjectDirs::from("com", "komik-ai", "KomikAI")
            .map(|d| d.data_dir().to_path_buf())
            .unwrap_or_else(|| {
                std::path::PathBuf::from(".")
                    .join("data")
                    .join("komik-ai")
            });

        let database_path = app_data_dir.join("database").join("comic_reader.db");
        let library_cache_dir = app_data_dir.join("library");
        let ocr_cache_dir = app_data_dir.join("cache").join("ocr");
        let log_dir = app_data_dir.join("logs");

        Self {
            app_data_dir,
            database_path,
            library_cache_dir,
            ocr_cache_dir,
            log_dir,
            database: DatabaseConfig::default(),
            logging: LoggingConfig::default(),
            reader: ReaderConfig::default(),
        }
    }
}

impl AppConfig {
    /// Load configuration from filesystem
    /// Priority: default < config file < environment variables
    pub fn load() -> AppResult<Self> {
        let mut cfg = config::Config::builder();

        // Start with defaults
        cfg = cfg.add_source(config::Config::try_from(&AppConfig::default())?);

        // Override with config file if exists
        let config_path = AppConfig::default()
            .app_data_dir
            .join("config")
            .join("config.toml");

        if config_path.exists() {
            cfg = cfg.add_source(config::File::from(config_path).required(false));
        }

        // Override with environment variables (prefix: KOMIK_AI_)
        cfg = cfg.add_source(
            config::Environment::with_prefix("KOMIK_AI")
                .separator("_")
                .try_parsing(true),
        );

        let settings = cfg.build()?;
        let app_config: AppConfig = settings.try_deserialize()?;

        // Ensure all directories exist
        app_config.ensure_directories()?;

        Ok(app_config)
    }

    /// Create all required directories
    pub fn ensure_directories(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.app_data_dir)?;
        std::fs::create_dir_all(
            &self
                .database_path
                .parent()
                .expect("Database path should have a parent directory"),
        )?;
        std::fs::create_dir_all(&self.library_cache_dir)?;
        std::fs::create_dir_all(&self.ocr_cache_dir)?;
        std::fs::create_dir_all(&self.log_dir)?;
        Ok(())
    }
}
