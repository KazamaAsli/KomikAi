-- Translation Engine Migration
-- Phase 5.8: AI Translation Engine

-- Store translated text for OCR blocks / bubble regions
CREATE TABLE IF NOT EXISTS translations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    page_id INTEGER NOT NULL REFERENCES pages(id) ON DELETE CASCADE,
    block_source TEXT NOT NULL, -- 'ocr' or 'bubble'
    block_id INTEGER, -- ocr_block_id or bubble_region_id
    source_text TEXT NOT NULL,
    translated_text TEXT NOT NULL,
    source_lang TEXT NOT NULL DEFAULT 'ja',
    target_lang TEXT NOT NULL DEFAULT 'en',
    provider TEXT NOT NULL DEFAULT 'mock',
    model TEXT,
    confidence REAL,
    prompt_hash TEXT,
    is_verified INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- History of translation runs
CREATE TABLE IF NOT EXISTS translation_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comic_id INTEGER REFERENCES comics(id) ON DELETE SET NULL,
    page_id INTEGER REFERENCES pages(id) ON DELETE SET NULL,
    job_id INTEGER,
    total_blocks INTEGER NOT NULL DEFAULT 0,
    translated_blocks INTEGER NOT NULL DEFAULT 0,
    provider TEXT NOT NULL,
    model TEXT,
    source_lang TEXT NOT NULL DEFAULT 'ja',
    target_lang TEXT NOT NULL DEFAULT 'en',
    prompt_style TEXT,
    total_duration_ms INTEGER NOT NULL DEFAULT 0,
    total_tokens INTEGER,
    status TEXT NOT NULL DEFAULT 'running'
        CHECK(status IN ('running', 'paused', 'completed', 'cancelled', 'error')),
    error_message TEXT,
    cache_hits INTEGER NOT NULL DEFAULT 0,
    cache_misses INTEGER NOT NULL DEFAULT 0,
    started_at TEXT NOT NULL DEFAULT (datetime('now')),
    finished_at TEXT
);

-- Cache table for translation results (persistent across app restarts)
CREATE TABLE IF NOT EXISTS translation_cache (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    cache_hash TEXT NOT NULL,
    page_hash TEXT,
    source_text TEXT NOT NULL,
    translated_text TEXT NOT NULL,
    prompt_hash TEXT,
    target_lang TEXT NOT NULL,
    provider TEXT NOT NULL,
    model TEXT,
    hit_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_accessed TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_translations_page ON translations(page_id);
CREATE INDEX IF NOT EXISTS idx_translations_block ON translations(block_source, block_id);
CREATE INDEX IF NOT EXISTS idx_translation_runs_comic ON translation_runs(comic_id);
CREATE INDEX IF NOT EXISTS idx_translation_runs_status ON translation_runs(status);
CREATE UNIQUE INDEX IF NOT EXISTS idx_translation_cache_hash ON translation_cache(cache_hash);
CREATE INDEX IF NOT EXISTS idx_translation_cache_page ON translation_cache(page_hash);
