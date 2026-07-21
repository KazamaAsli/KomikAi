-- Initial Schema for AI Comic Reader
-- Based on Master Prompt 2 Database Design

-- Series table: groups comics into series
CREATE TABLE IF NOT EXISTS series (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL UNIQUE,
    author TEXT,
    genre TEXT,
    description TEXT,
    cover_path TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Comics table: represents a single comic file
CREATE TABLE IF NOT EXISTS comics (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    series_id INTEGER REFERENCES series(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    file_path TEXT NOT NULL UNIQUE,
    file_format TEXT NOT NULL CHECK(file_format IN ('cbz', 'cbr', 'folder', 'pdf')),
    file_size INTEGER,
    page_count INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER DEFAULT 0,
    metadata_json TEXT,
    cover_thumb_path TEXT,
    added_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Pages table: individual pages within a comic
CREATE TABLE IF NOT EXISTS pages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comic_id INTEGER NOT NULL REFERENCES comics(id) ON DELETE CASCADE,
    page_number INTEGER NOT NULL CHECK(page_number >= 1),
    image_hash TEXT,
    width INTEGER,
    height INTEGER,
    file_size INTEGER,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(comic_id, page_number)
);

-- OCR regions: detected text regions on a page
CREATE TABLE IF NOT EXISTS ocr_regions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    page_id INTEGER NOT NULL REFERENCES pages(id) ON DELETE CASCADE,
    region_index INTEGER NOT NULL,
    bbox_x REAL NOT NULL,
    bbox_y REAL NOT NULL,
    bbox_width REAL NOT NULL,
    bbox_height REAL NOT NULL,
    original_text TEXT NOT NULL,
    confidence REAL,
    source_language TEXT,
    ocr_engine_version TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Translations: translation results for OCR regions
CREATE TABLE IF NOT EXISTS translations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ocr_region_id INTEGER NOT NULL UNIQUE REFERENCES ocr_regions(id) ON DELETE CASCADE,
    translated_text TEXT NOT NULL,
    target_language TEXT NOT NULL DEFAULT 'id',
    model_used TEXT NOT NULL,
    confidence REAL,
    is_verified INTEGER NOT NULL DEFAULT 0,
    translated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Bookmarks: user bookmarks for pages
CREATE TABLE IF NOT EXISTS bookmarks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comic_id INTEGER NOT NULL REFERENCES comics(id) ON DELETE CASCADE,
    page_number INTEGER NOT NULL CHECK(page_number >= 1),
    label TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(comic_id, page_number)
);

-- Reading history: tracking reading progress per comic
CREATE TABLE IF NOT EXISTS reading_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    comic_id INTEGER NOT NULL UNIQUE REFERENCES comics(id) ON DELETE CASCADE,
    last_page INTEGER NOT NULL DEFAULT 1 CHECK(last_page >= 1),
    total_read_pages INTEGER NOT NULL DEFAULT 0,
    started_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_read_at TEXT NOT NULL DEFAULT (datetime('now')),
    completed INTEGER NOT NULL DEFAULT 0
);

-- Settings: key-value application settings
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Full-Text Search virtual table for comics
CREATE VIRTUAL TABLE IF NOT EXISTS comics_fts USING fts5(
    title,
    author,
    genre,
    content='comics',
    content_rowid='id'
);

-- Triggers to keep FTS index in sync
CREATE TRIGGER IF NOT EXISTS comics_ai AFTER INSERT ON comics BEGIN
    INSERT INTO comics_fts(rowid, title, author, genre)
    VALUES (new.id, new.title, json_extract(new.metadata_json, '$.author'), json_extract(new.metadata_json, '$.genre'));
END;

CREATE TRIGGER IF NOT EXISTS comics_ad AFTER DELETE ON comics BEGIN
    INSERT INTO comics_fts(comics_fts, rowid, title, author, genre)
    VALUES ('delete', old.id, old.title, json_extract(old.metadata_json, '$.author'), json_extract(old.metadata_json, '$.genre'));
END;

CREATE TRIGGER IF NOT EXISTS comics_au AFTER UPDATE ON comics BEGIN
    INSERT INTO comics_fts(comics_fts, rowid, title, author, genre)
    VALUES ('delete', old.id, old.title, json_extract(old.metadata_json, '$.author'), json_extract(old.metadata_json, '$.genre'));
    INSERT INTO comics_fts(rowid, title, author, genre)
    VALUES (new.id, new.title, json_extract(new.metadata_json, '$.author'), json_extract(new.metadata_json, '$.genre'));
END;

-- Default settings
INSERT OR IGNORE INTO settings (key, value) VALUES ('ocr_engine_version', '0.0.0');
INSERT OR IGNORE INTO settings (key, value) VALUES ('translation_model', 'none');
INSERT OR IGNORE INTO settings (key, value) VALUES ('ocr_source_language', 'auto');
INSERT OR IGNORE INTO settings (key, value) VALUES ('target_language', 'id');
INSERT OR IGNORE INTO settings (key, value) VALUES ('reader_display_mode', 'single');
INSERT OR IGNORE INTO settings (key, value) VALUES ('translation_display_mode', 'overlay');
INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'dark');
INSERT OR IGNORE INTO settings (key, value) VALUES ('cache_max_size_mb', '5120');

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_comics_series_id ON comics(series_id);
CREATE INDEX IF NOT EXISTS idx_comics_title ON comics(title);
CREATE INDEX IF NOT EXISTS idx_pages_comic_id ON pages(comic_id);
CREATE INDEX IF NOT EXISTS idx_ocr_regions_page_id ON ocr_regions(page_id);
CREATE INDEX IF NOT EXISTS idx_bookmarks_comic_id ON bookmarks(comic_id);
CREATE INDEX IF NOT EXISTS idx_reading_history_last_read ON reading_history(last_read_at DESC);
