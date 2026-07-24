# Known Issues

## Active Issues

### 1. OCR Auto Rotation Not Implemented
**Status**: Reserved placeholder
**Description**: The OCR preprocessing pipeline has an `auto_rotate` configuration option, but the actual rotation detection and correction logic has not been implemented yet. When enabled, it logs a warning and notes the rotation in the applied steps list without performing any transformation.
**Impact**: Low — rotation is rare in scanned comics. The option defaults to `false`.

### 2. Mock Backends for OCR and Translation
**Status**: Intended for development
**Description**: The OCR engine and translation provider both have mock implementations that return simulated data. The translation service uses `MockTranslationProvider` by default. To use real AI translation, users must configure an OpenAI-compatible API key via environment variables or the app settings.
**Impact**: Medium — users must set up API keys before real translation works.

### 3. Image Processing Backend Limited
**Status**: Functional with basic algorithms
**Description**: The inpainting engine provides three backends (`FastInterpolation`, `PatchMatch`, `EdgeAware`) which are all CPU-based algorithms. There is no GPU-accelerated inpainting available. Performance on large high-resolution pages may be slow.
**Impact**: Medium — acceptable for typical manga/comic pages, but may be slow for very high-resolution images.

### 4. Database Connection Pool Limitation
**Status**: By design
**Description**: SQLite is configured with `max_connections(1)` which limits database access to a single writer. While this ensures data integrity, it may become a bottleneck when multiple services (OCR, translation, batch processing) attempt database writes concurrently.
**Impact**: Low — for typical single-user usage, this is not an issue.

### 5. Memory Usage with Large Libraries
**Status**: Needs optimization
**Description**: The library browser currently loads all comic metadata into memory when browsing. For very large libraries (10,000+ comics), this may cause increased memory usage.
**Impact**: Low-Medium — libraries with hundreds of comics work fine.

### 6. No CBR/RAR Support
**Status**: Planned for a future update (not yet scheduled)
**Description**: Only CBZ (ZIP) and folder-based comics are supported. CBR (RAR) archives are not yet supported.
**Impact**: Medium — users with CBR collections need to convert to CBZ.

## Resolved Issues

### R1. Timestamp Inconsistency (Phase 5.12)
**Status**: ✅ Fixed
**Description**: Timestamps generated in Rust code used Unix epoch seconds while SQLite `datetime('now')` used ISO 8601 format. Fixed by standardizing on Unix epoch seconds format with the `ts:` prefix removed.

### R2. Dead Code Warnings (Phase 5.12)
**Status**: ✅ Fixed
**Description**: Unused `JPEG_QUALITY` constant, `db_pool` helper function, and some struct fields generated compiler dead_code warnings. All resolved.

### R3. Batch Worker Placeholder (Phase 5.12)
**Status**: ✅ Fixed
**Description**: The `BackgroundWorker::execute_job` method had a TODO comment and simulated processing with a sleep. Now it uses a `JobDispatcher` to dispatch to actual services.
