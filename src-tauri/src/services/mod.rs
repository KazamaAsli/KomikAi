mod bookmark;
pub mod bubble_service;
mod history;
pub mod import_engine;
mod library;
pub mod ocr_service;
mod reader;
mod search;
mod settings;
pub mod translation_service;

pub use bookmark::*;
pub use bubble_service::*;
pub use history::*;
pub use import_engine::*;
pub use library::*;
pub use ocr_service::*;
pub use reader::*;
pub use search::*;
pub use settings::*;
pub use translation_service::*;

use sqlx::SqlitePool;

/// Shared database access for services
pub(crate) fn db_pool(pool: &SqlitePool) -> &SqlitePool {
    pool
}
