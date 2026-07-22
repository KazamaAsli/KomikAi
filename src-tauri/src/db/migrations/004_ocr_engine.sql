-- OCR Engine Migration
-- Phase 5.6: OCR Engine Foundation

-- Track OCR processing per page
CREATE TABLE IF NOT EXISTS ocr_pages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    page_id INTEGER NOT NULL REFERENCES pages(id) ON DELETE CASCADE,
    page_hash TEXT, -- hash of the page image at time of OCR
    engine_used TEXT NOT NULL DEFAULT 'mock',
    engine_version TEXT,
    preprocess_pipeline TEXT, -- JSON: which preprocessing steps were applied
    total_blocks INTEGER NOT NULL DEFAULT 0,
    average_confidence REAL,
    processing_time_ms INTEGER, -- how long OCR took
    error_message TEXT,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK(status IN ('pending', 'processing', 'completed', 'failed', 'cached')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Individual text blocks from OCR
CREATE TABLE IF NOT EXISTS ocr_blocks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ocr_page_id INTEGER NOT NULL REFERENCES ocr_pages(id) ON DELETE CASCADE,
    page_id INTEGER REFERENCES pages(id) ON DELETE SET NULL,
    block_index INTEGER NOT NULL,
    text TEXT NOT NULL,
    confidence REAL,
    bbox_x REAL NOT NULL,
    bbox_y REAL NOT NULL,
    bbox_width REAL NOT NULL,
    bbox_height REAL NOT NULL,
    rotation REAL DEFAULT 0,
    language TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- History of OCR runs
CREATE TABLE IF NOT EXISTS ocr_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comic_id INTEGER REFERENCES comics(id) ON DELETE SET NULL,
    total_pages INTEGER NOT NULL DEFAULT 0,
    processed_pages INTEGER NOT NULL DEFAULT 0,
    total_blocks INTEGER NOT NULL DEFAULT 0,
    backend_used TEXT NOT NULL,
    preprocess_config TEXT, -- JSON
    total_duration_ms INTEGER,
    status TEXT NOT NULL DEFAULT 'running'
        CHECK(status IN ('running', 'completed', 'cancelled', 'error')),
    error_message TEXT,
    started_at TEXT NOT NULL DEFAULT (datetime('now')),
    finished_at TEXT
);

-- Indexes for performance
CREATE UNIQUE INDEX IF NOT EXISTS idx_ocr_pages_page_id ON ocr_pages(page_id);
CREATE INDEX IF NOT EXISTS idx_ocr_pages_hash ON ocr_pages(page_hash);
CREATE INDEX IF NOT EXISTS idx_ocr_pages_status ON ocr_pages(status);
CREATE INDEX IF NOT EXISTS idx_ocr_blocks_page ON ocr_blocks(ocr_page_id);
CREATE INDEX IF NOT EXISTS idx_ocr_blocks_page_id ON ocr_blocks(page_id);
CREATE INDEX IF NOT EXISTS idx_ocr_runs_comic ON ocr_runs(comic_id);
CREATE INDEX IF NOT EXISTS idx_ocr_runs_status ON ocr_runs(status);
