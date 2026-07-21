use std::sync::Arc;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

use crate::config::AppConfig;
use crate::error::AppResult;
use crate::services::{
    BookmarkService, HistoryService, LibraryService, ReaderService, SearchService, SettingsService,
};

/// Shared application state, accessible from all Tauri commands
#[derive(Clone)]
pub struct AppState {
    /// Application configuration
    pub config: AppConfig,

    /// Database connection pool
    pub db: SqlitePool,

    // --- Services ---
    pub library: Arc<dyn LibraryService + Send + Sync>,
    pub reader: Arc<dyn ReaderService + Send + Sync>,
    pub bookmark: Arc<dyn BookmarkService + Send + Sync>,
    pub history: Arc<dyn HistoryService + Send + Sync>,
    pub search: Arc<dyn SearchService + Send + Sync>,
    pub settings: Arc<dyn SettingsService + Send + Sync>,

    // For future: OCR, Translation, Cache services
}

impl AppState {
    /// Initialize the application state
    pub async fn new(config: AppConfig) -> AppResult<Self> {
        // Create database connection pool
        // Use SqliteConnectOptions for proper path handling and auto-creation
        let connect_opts = SqliteConnectOptions::new()
            .filename(&config.database_path)
            .create_if_missing(true);

        let db = SqlitePoolOptions::new()
            .max_connections(1) // SQLite single writer
            .connect_with(connect_opts)
            .await?;

        // Run database migrations
        Self::run_migrations(&db).await?;

        // Configure SQLite pragmas
        Self::configure_database(&db, &config).await?;

        // Create services
        let library = Arc::new(crate::services::LibraryServiceImpl::new(db.clone()));
        let reader = Arc::new(crate::services::ReaderServiceImpl::new(
            db.clone(),
            config.library_cache_dir.clone(),
        ));
        let bookmark = Arc::new(crate::services::BookmarkServiceImpl::new(db.clone()));
        let history = Arc::new(crate::services::HistoryServiceImpl::new(db.clone()));
        let search = Arc::new(crate::services::SearchServiceImpl::new(db.clone()));
        let settings = Arc::new(crate::services::SettingsServiceImpl::new(db.clone()));

        Ok(Self {
            config,
            db,
            library,
            reader,
            bookmark,
            history,
            search,
            settings,
        })
    }

    async fn run_migrations(db: &SqlitePool) -> AppResult<()> {
        let migration_sql = include_str!("./db/migrations/001_initial.sql");
        sqlx::raw_sql(migration_sql).execute(db).await?;
        tracing::info!("Database migrations applied successfully");
        Ok(())
    }

    async fn configure_database(db: &SqlitePool, config: &AppConfig) -> AppResult<()> {
        let db_config = &config.database;

        if db_config.wal_mode {
            sqlx::raw_sql("PRAGMA journal_mode=WAL;")
                .execute(db)
                .await?;
        }

        sqlx::query(&format!(
            "PRAGMA cache_size={};",
            db_config.cache_size_kb
        ))
        .execute(db)
        .await?;

        sqlx::query(&format!(
            "PRAGMA busy_timeout={};",
            db_config.busy_timeout_ms
        ))
        .execute(db)
        .await?;

        sqlx::raw_sql("PRAGMA foreign_keys=ON;").execute(db).await?;
        sqlx::raw_sql("PRAGMA synchronous=NORMAL;")
            .execute(db)
            .await?;

        tracing::info!("Database configured with WAL mode, cache={}KB", db_config.cache_size_kb);
        Ok(())
    }
}
