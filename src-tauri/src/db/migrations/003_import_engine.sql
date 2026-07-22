-- Phase 5.3: Import Engine
-- Adds filename, extension, relative_path to pages
-- Adds import_history table for tracking imports

-- Update pages table with new columns
ALTER TABLE pages ADD COLUMN filename TEXT;
ALTER TABLE pages ADD COLUMN extension TEXT;
ALTER TABLE pages ADD COLUMN relative_path TEXT;

-- Import history table for tracking all imports
CREATE TABLE IF NOT EXISTS import_history (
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
);

-- Indexes for import_history
CREATE INDEX IF NOT EXISTS idx_import_history_status ON import_history(status);
CREATE INDEX IF NOT EXISTS idx_import_history_hash ON import_history(file_hash);
CREATE INDEX IF NOT EXISTS idx_import_history_comic ON import_history(comic_id);
CREATE INDEX IF NOT EXISTS idx_import_history_started ON import_history(started_at DESC);

-- Index on pages for new columns
CREATE INDEX IF NOT EXISTS idx_pages_hash ON pages(image_hash);
CREATE INDEX IF NOT EXISTS idx_pages_filename ON pages(filename);
