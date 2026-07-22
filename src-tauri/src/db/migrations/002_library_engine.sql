-- Phase 2: Library Engine & Reader Engine
-- Adds favorites, file hash, volume, chapter, language support

-- Add new columns to comics table
ALTER TABLE comics ADD COLUMN is_favorite INTEGER NOT NULL DEFAULT 0;
ALTER TABLE comics ADD COLUMN file_hash TEXT;
ALTER TABLE comics ADD COLUMN volume TEXT;
ALTER TABLE comics ADD COLUMN chapter TEXT;
ALTER TABLE comics ADD COLUMN language TEXT DEFAULT 'ja';

-- Index for favorites queries
CREATE INDEX IF NOT EXISTS idx_comics_favorite ON comics(is_favorite);
CREATE INDEX IF NOT EXISTS idx_comics_file_hash ON comics(file_hash);

-- Update FTS triggers to include new metadata
DROP TRIGGER IF EXISTS comics_ai;
CREATE TRIGGER comics_ai AFTER INSERT ON comics BEGIN
    INSERT INTO comics_fts(rowid, title, author, genre)
    VALUES (new.id, new.title, json_extract(new.metadata_json, '$.author'), json_extract(new.metadata_json, '$.genre'));
END;

DROP TRIGGER IF EXISTS comics_ad;
CREATE TRIGGER comics_ad AFTER DELETE ON comics BEGIN
    INSERT INTO comics_fts(comics_fts, rowid, title, author, genre)
    VALUES ('delete', old.id, old.title, json_extract(old.metadata_json, '$.author'), json_extract(old.metadata_json, '$.genre'));
END;

DROP TRIGGER IF EXISTS comics_au;
CREATE TRIGGER comics_au AFTER UPDATE ON comics BEGIN
    INSERT INTO comics_fts(comics_fts, rowid, title, author, genre)
    VALUES ('delete', old.id, old.title, json_extract(old.metadata_json, '$.author'), json_extract(old.metadata_json, '$.genre'));
    INSERT INTO comics_fts(rowid, title, author, genre)
    VALUES (new.id, new.title, json_extract(new.metadata_json, '$.author'), json_extract(new.metadata_json, '$.genre'));
END;
