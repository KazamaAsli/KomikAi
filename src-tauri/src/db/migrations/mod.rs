/// Database migrations for SQLite schema
pub const INITIAL_SQL: &str = include_str!("001_initial.sql");
pub const LIBRARY_ENGINE_SQL: &str = include_str!("002_library_engine.sql");
pub const IMPORT_ENGINE_SQL: &str = include_str!("003_import_engine.sql");
pub const OCR_ENGINE_SQL: &str = include_str!("004_ocr_engine.sql");
pub const BUBBLE_DETECTION_SQL: &str = include_str!("005_bubble_detection.sql");
pub const TRANSLATION_ENGINE_SQL: &str = include_str!("006_translation_engine.sql");
pub const BATCH_QUEUE_SQL: &str = include_str!("007_batch_queue.sql");
