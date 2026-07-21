mod library;
mod reader;
mod bookmark;
mod history;
mod search;
mod settings;

pub use library::*;
pub use reader::*;
pub use bookmark::*;
pub use history::*;
pub use search::*;
pub use settings::*;

use sqlx::SqlitePool;

/// Shared database access for services
pub(crate) fn db_pool(pool: &SqlitePool) -> &SqlitePool {
    pool
}
