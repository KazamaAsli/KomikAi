use std::sync::Arc;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

use crate::config::AppConfig;
use crate::error::AppResult;
use std::sync::atomic::AtomicBool;

use crate::batch_processing::persistence::BatchPersistence;
use crate::batch_processing::queue::QueueManager;
use crate::batch_processing::worker::{BackgroundWorker, JobDispatcher};
use crate::image_processing::engine::ImageProcessingEngine;
use crate::overlay::renderer::OverlayRenderer;
use crate::services::{
    BookmarkService, BubbleService, HistoryService, ImportEngineService, LibraryService,
    OcrService, ReaderService, SearchService, SettingsService, TranslationService,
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

    // Import Engine
    pub import_engine: Arc<dyn ImportEngineService + Send + Sync>,
    pub import_engine_cancel: Arc<AtomicBool>,

    // OCR Engine
    pub ocr: Arc<dyn OcrService + Send + Sync>,
    pub ocr_cancel: Arc<AtomicBool>,

    // Bubble Detection Engine
    pub bubble: Arc<dyn BubbleService + Send + Sync>,
    pub bubble_cancel: Arc<AtomicBool>,

    // Translation Engine
    pub translation: Arc<dyn TranslationService + Send + Sync>,
    pub translation_cancel: Arc<AtomicBool>,

    // Overlay Engine
    pub overlay: Arc<OverlayRenderer>,

    // Image Processing Engine
    pub image_processing: Arc<ImageProcessingEngine>,

    // Batch Processing Queue
    pub batch_queue: Arc<QueueManager>,
    pub batch_persistence: Arc<BatchPersistence>,
    pub batch_worker: Arc<BackgroundWorker>,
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
        let library = Arc::new(crate::services::LibraryServiceImpl::new(
            db.clone(),
            config.library_cache_dir.clone(),
        ));
        let reader = Arc::new(crate::services::ReaderServiceImpl::new(
            db.clone(),
            config.library_cache_dir.clone(),
        ));
        let bookmark = Arc::new(crate::services::BookmarkServiceImpl::new(db.clone()));
        let history = Arc::new(crate::services::HistoryServiceImpl::new(db.clone()));
        let search = Arc::new(crate::services::SearchServiceImpl::new(db.clone()));
        let settings = Arc::new(crate::services::SettingsServiceImpl::new(db.clone()));
        let import_engine = Arc::new(crate::services::ImportEngineServiceImpl::new(
            db.clone(),
            config.library_cache_dir.clone(),
        ));
        let ocr = Arc::new(crate::services::OcrServiceImpl::new(
            db.clone(),
            Default::default(),
        ));
        let bubble = Arc::new(crate::services::BubbleServiceImpl::new(db.clone()));
        let translation = Arc::new(crate::services::TranslationServiceImpl::new(db.clone()));
        let overlay = Arc::new(OverlayRenderer::new(
            crate::overlay::config::OverlayConfig::default(),
            crate::overlay::style::OverlayStyle::default(),
        ));

        let image_processing = Arc::new(ImageProcessingEngine::new(
            crate::image_processing::config::ImageProcessingConfig::default(),
        ));

        // Initialize batch processing queue
        let batch_queue = Arc::new(QueueManager::new());
        let batch_persistence = Arc::new(BatchPersistence::new(db.clone()));
        let batch_worker = Arc::new(BackgroundWorker::new(
            batch_queue.clone(),
            batch_persistence.clone(),
        ));

        // Configure the job dispatcher with service references
        {
            let dispatcher = JobDispatcher {
                ocr_service: Some(ocr.clone() as Arc<dyn crate::services::OcrService + Send + Sync>),
                bubble_service: Some(
                    bubble.clone() as Arc<dyn crate::services::BubbleService + Send + Sync>
                ),
                translation_service: Some(translation.clone()
                    as Arc<dyn crate::services::TranslationService + Send + Sync>),
                image_processing: Some(image_processing.clone()),
            };
            batch_worker.set_dispatcher(dispatcher).await;
        }

        // Load existing jobs from DB into memory
        if let Ok(jobs) = batch_persistence.load_jobs().await {
            for job in jobs {
                let queued_job = if job.status == crate::batch_processing::JobStatus::Running {
                    // Reset running jobs from previous session to queued
                    crate::batch_processing::JobInfo {
                        status: crate::batch_processing::JobStatus::Queued,
                        started_at: None,
                        finished_at: None,
                        ..job
                    }
                } else {
                    job
                };
                batch_queue.add_job(queued_job).await;
            }
        }

        Ok(Self {
            config,
            db,
            library,
            reader,
            bookmark,
            history,
            search,
            settings,
            import_engine,
            import_engine_cancel: Arc::new(AtomicBool::new(false)),
            ocr,
            ocr_cancel: Arc::new(AtomicBool::new(false)),
            bubble,
            bubble_cancel: Arc::new(AtomicBool::new(false)),
            translation,
            translation_cancel: Arc::new(AtomicBool::new(false)),
            overlay,
            image_processing,
            batch_queue,
            batch_persistence,
            batch_worker,
        })
    }

    async fn run_migrations(db: &SqlitePool) -> AppResult<()> {
        let initial_sql = include_str!("./db/migrations/001_initial.sql");
        sqlx::raw_sql(initial_sql).execute(db).await?;

        // Phase 2: Library Engine migration (safe to run multiple times)
        // Run each statement separately since ALTER TABLE ADD COLUMN fails if column exists
        // We use a pragmatic approach: try each ALTER and ignore errors
        let statements = [
            "ALTER TABLE comics ADD COLUMN is_favorite INTEGER NOT NULL DEFAULT 0;",
            "ALTER TABLE comics ADD COLUMN file_hash TEXT;",
            "ALTER TABLE comics ADD COLUMN volume TEXT;",
            "ALTER TABLE comics ADD COLUMN chapter TEXT;",
            "ALTER TABLE comics ADD COLUMN language TEXT DEFAULT 'ja';",
        ];
        for stmt in statements {
            let _ = sqlx::raw_sql(stmt).execute(db).await;
        }

        // Create indexes (IF NOT EXISTS is built into CREATE INDEX)
        let _ =
            sqlx::raw_sql("CREATE INDEX IF NOT EXISTS idx_comics_favorite ON comics(is_favorite);")
                .execute(db)
                .await;
        let _ =
            sqlx::raw_sql("CREATE INDEX IF NOT EXISTS idx_comics_file_hash ON comics(file_hash);")
                .execute(db)
                .await;

        // Update FTS triggers - drop and recreate
        let _ = sqlx::raw_sql("DROP TRIGGER IF EXISTS comics_ai;")
            .execute(db)
            .await;
        let _ = sqlx::raw_sql("DROP TRIGGER IF EXISTS comics_ad;")
            .execute(db)
            .await;
        let _ = sqlx::raw_sql("DROP TRIGGER IF EXISTS comics_au;")
            .execute(db)
            .await;

        sqlx::raw_sql(
            "CREATE TRIGGER comics_ai AFTER INSERT ON comics BEGIN
                INSERT INTO comics_fts(rowid, title, author, genre)
                VALUES (new.id, new.title, json_extract(new.metadata_json, '$.author'), json_extract(new.metadata_json, '$.genre'));
            END;"
        ).execute(db).await?;

        sqlx::raw_sql(
            "CREATE TRIGGER comics_ad AFTER DELETE ON comics BEGIN
                INSERT INTO comics_fts(comics_fts, rowid, title, author, genre)
                VALUES ('delete', old.id, old.title, json_extract(old.metadata_json, '$.author'), json_extract(old.metadata_json, '$.genre'));
            END;"
        ).execute(db).await?;

        sqlx::raw_sql(
            "CREATE TRIGGER comics_au AFTER UPDATE ON comics BEGIN
                INSERT INTO comics_fts(comics_fts, rowid, title, author, genre)
                VALUES ('delete', old.id, old.title, json_extract(old.metadata_json, '$.author'), json_extract(old.metadata_json, '$.genre'));
                INSERT INTO comics_fts(rowid, title, author, genre)
                VALUES (new.id, new.title, json_extract(new.metadata_json, '$.author'), json_extract(new.metadata_json, '$.genre'));
            END;"
        ).execute(db).await?;

        // Phase 6: Translation Engine migration
        let translation_sql = include_str!("./db/migrations/006_translation_engine.sql");
        let _ = sqlx::raw_sql(translation_sql).execute(db).await;

        // Phase 5: Bubble Detection Engine migration
        let bubble_sql = include_str!("./db/migrations/005_bubble_detection.sql");
        let _ = sqlx::raw_sql(bubble_sql).execute(db).await;

        // Phase 4: OCR Engine migration
        let ocr_sql = include_str!("./db/migrations/004_ocr_engine.sql");
        let _ = sqlx::raw_sql(ocr_sql).execute(db).await;

        // Phase 3: Import Engine migration
        // Run each statement separately to handle idempotent ALTER TABLE
        let phase3_statements = [
            "ALTER TABLE pages ADD COLUMN filename TEXT;",
            "ALTER TABLE pages ADD COLUMN extension TEXT;",
            "ALTER TABLE pages ADD COLUMN relative_path TEXT;",
        ];
        for stmt in phase3_statements {
            let _ = sqlx::raw_sql(stmt).execute(db).await;
        }

        // Create import_history table
        let _ = sqlx::raw_sql(
            "CREATE TABLE IF NOT EXISTS import_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                source_path TEXT NOT NULL,
                comic_id INTEGER REFERENCES comics(id) ON DELETE SET NULL,
                file_hash TEXT,
                file_format TEXT NOT NULL,
                total_pages INTEGER NOT NULL DEFAULT 0,
                imported_pages INTEGER NOT NULL DEFAULT 0,
                skipped_pages INTEGER NOT NULL DEFAULT 0,
                corrupt_pages INTEGER NOT NULL DEFAULT 0,
                file_size INTEGER,
                status TEXT NOT NULL DEFAULT 'pending' CHECK(status IN ('pending', 'scanning', 'importing', 'completed', 'cancelled', 'error')),
                error_message TEXT,
                started_at TEXT NOT NULL DEFAULT (datetime('now')),
                finished_at TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );"
        ).execute(db).await;

        // Create indexes
        let _ = sqlx::raw_sql(
            "CREATE INDEX IF NOT EXISTS idx_import_history_status ON import_history(status);",
        )
        .execute(db)
        .await;
        let _ = sqlx::raw_sql(
            "CREATE INDEX IF NOT EXISTS idx_import_history_hash ON import_history(file_hash);",
        )
        .execute(db)
        .await;
        let _ = sqlx::raw_sql(
            "CREATE INDEX IF NOT EXISTS idx_import_history_comic ON import_history(comic_id);",
        )
        .execute(db)
        .await;
        let _ = sqlx::raw_sql("CREATE INDEX IF NOT EXISTS idx_import_history_started ON import_history(started_at DESC);").execute(db).await;
        let _ = sqlx::raw_sql("CREATE INDEX IF NOT EXISTS idx_pages_hash ON pages(image_hash);")
            .execute(db)
            .await;
        let _ = sqlx::raw_sql("CREATE INDEX IF NOT EXISTS idx_pages_filename ON pages(filename);")
            .execute(db)
            .await;

        // Phase 5.11: Batch Processing Queue migration
        let batch_sql = include_str!("./db/migrations/007_batch_queue.sql");
        let _ = sqlx::raw_sql(batch_sql).execute(db).await;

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

        sqlx::query(&format!("PRAGMA cache_size={};", db_config.cache_size_kb))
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

        tracing::info!(
            "Database configured with WAL mode, cache={}KB",
            db_config.cache_size_kb
        );
        Ok(())
    }
}
