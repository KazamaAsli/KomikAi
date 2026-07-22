-- Bubble Detection Engine Migration
-- Phase 5.7: Bubble Detection Engine

-- Detected bubble regions on pages
CREATE TABLE IF NOT EXISTS bubble_regions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    page_id INTEGER NOT NULL REFERENCES pages(id) ON DELETE CASCADE,
    bubble_index INTEGER NOT NULL,
    bubble_type TEXT NOT NULL DEFAULT 'unknown'
        CHECK(bubble_type IN ('speech', 'thought', 'caption', 'narration', 'unknown')),
    bbox_x REAL NOT NULL,
    bbox_y REAL NOT NULL,
    bbox_width REAL NOT NULL,
    bbox_height REAL NOT NULL,
    center_x REAL NOT NULL,
    center_y REAL NOT NULL,
    area_fraction REAL NOT NULL,
    confidence REAL NOT NULL DEFAULT 0.0,
    aspect_ratio REAL NOT NULL,
    roundness REAL NOT NULL,
    contour_json TEXT, -- JSON array of [x,y] points
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Links between bubbles and OCR blocks
CREATE TABLE IF NOT EXISTS bubble_links (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    bubble_region_id INTEGER NOT NULL REFERENCES bubble_regions(id) ON DELETE CASCADE,
    ocr_block_id INTEGER, -- nullable for future OCR tables
    ocr_page_id INTEGER, -- reference to ocr_pages
    iou_score REAL NOT NULL DEFAULT 0.0,
    centroid_distance REAL NOT NULL DEFAULT 0.0,
    overlap_fraction REAL NOT NULL DEFAULT 0.0,
    match_confidence REAL NOT NULL DEFAULT 0.0,
    match_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- History of bubble detection runs
CREATE TABLE IF NOT EXISTS bubble_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    page_id INTEGER REFERENCES pages(id) ON DELETE SET NULL,
    comic_id INTEGER REFERENCES comics(id) ON DELETE SET NULL,
    total_bubbles INTEGER NOT NULL DEFAULT 0,
    matched_bubbles INTEGER NOT NULL DEFAULT 0,
    total_ocr_blocks INTEGER NOT NULL DEFAULT 0,
    detection_config TEXT, -- JSON: detection parameters used
    processing_time_ms INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'completed'
        CHECK(status IN ('running', 'completed', 'cancelled', 'error')),
    error_message TEXT,
    page_hash TEXT,
    ocr_hash TEXT,
    started_at TEXT NOT NULL DEFAULT (datetime('now')),
    finished_at TEXT
);

-- Indexes
CREATE UNIQUE INDEX IF NOT EXISTS idx_bubble_regions_page_idx ON bubble_regions(page_id, bubble_index);
CREATE INDEX IF NOT EXISTS idx_bubble_regions_page ON bubble_regions(page_id);
CREATE INDEX IF NOT EXISTS idx_bubble_regions_type ON bubble_regions(bubble_type);
CREATE INDEX IF NOT EXISTS idx_bubble_links_region ON bubble_links(bubble_region_id);
CREATE INDEX IF NOT EXISTS idx_bubble_runs_page ON bubble_runs(page_id);
CREATE INDEX IF NOT EXISTS idx_bubble_runs_hash ON bubble_runs(page_hash);
