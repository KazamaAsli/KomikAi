use serde::Serialize;
use thiserror::Error;

/// Unified error type for the entire application
#[derive(Debug, Error, Serialize)]
pub enum AppError {
    // --- User / Validation ---
    #[error("Comic not found: {0}")]
    ComicNotFound(i64),

    #[error("Page not found: comic={comic_id}, page={page_number}")]
    PageNotFound {
        comic_id: i64,
        page_number: u32,
    },

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("File already exists in library: {0}")]
    DuplicateFile(String),

    // --- File System ---
    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Cannot read archive: {0}")]
    ArchiveError(String),

    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),

    #[error("File I/O error: {0}")]
    IoError(String),

    // --- OCR (placeholder for future) ---
    #[error("OCR processing failed: {0}")]
    OcrError(String),

    // --- Translation (placeholder for future) ---
    #[error("Translation failed: {0}")]
    TranslationError(String),

    // --- Cache ---
    #[error("Cache error: {0}")]
    CacheError(String),

    // --- Database ---
    #[error("Database error: {0}")]
    DatabaseError(String),

    // --- Configuration ---
    #[error("Configuration error: {0}")]
    ConfigError(String),

    // --- Internal ---
    #[error("Internal error: {0}")]
    InternalError(String),

    #[error("Task cancelled")]
    TaskCancelled,
}

// Implementasi dari std::convert::From untuk error umum
impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::IoError(err.to_string())
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::DatabaseError(err.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::InternalError(err.to_string())
    }
}

impl From<config::ConfigError> for AppError {
    fn from(err: config::ConfigError) -> Self {
        AppError::ConfigError(err.to_string())
    }
}

/// Result type alias using AppError
pub type AppResult<T> = Result<T, AppError>;
