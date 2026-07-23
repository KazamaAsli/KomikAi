# Changelog

All notable changes to this project will be documented in this file.

## [0.2.0] — 2026-07-23 — Release Candidate

### Added
- Batch processing queue with persistent job storage
- Background worker with service dispatching for OCR, bubble detection, and translation
- Image processing pipeline (mask generation, inpainting, blending)
- Translation overlay rendering with configurable styles
- Full-text search across comic library
- Bookmark and reading history tracking

### Changed
- Upgraded to Tauri v2
- Migrated state management to Zustand
- Refactored services to use trait-based architecture
- Improved error handling with unified `AppError` type
- Enhanced logging with structured JSON output

### Fixed
- Timestamp consistency across all modules (epoch seconds format)
- Removed dead code warnings (unused constants, functions, fields)
- Hardware-accelerated: none

### Performance
- Database: WAL mode, tuned cache size, busy timeout
- LRU caches for OCR, translation, bubble detection, and image processing
- Paginated queries for library browsing

## [0.1.0] — 2026-06-01 — Initial Development

### Added
- Project scaffolding with Tauri v2 + React + TypeScript
- Database schema: series, comics, pages, OCR regions, translations, bookmarks, reading history
- Comic library browser with grid view and search
- Basic comic reader with page navigation
- CBZ archive extraction
- Import engine for folders and CBZ files
- Mock OCR backend for development
- Mock translation provider for development
- Settings management
