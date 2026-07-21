use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ─── Series ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Series {
    pub id: i64,
    pub title: String,
    pub author: Option<String>,
    pub genre: Option<String>,
    pub description: Option<String>,
    pub cover_path: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesCreate {
    pub title: String,
    pub author: Option<String>,
    pub genre: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesUpdate {
    pub title: Option<String>,
    pub author: Option<String>,
    pub genre: Option<String>,
    pub description: Option<String>,
}

// ─── Comic ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Comic {
    pub id: i64,
    pub series_id: Option<i64>,
    pub title: String,
    pub file_path: String,
    pub file_format: String,
    pub file_size: Option<i64>,
    pub page_count: i64,
    pub sort_order: Option<i64>,
    pub metadata_json: Option<String>,
    pub cover_thumb_path: Option<String>,
    pub added_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComicDTO {
    pub id: i64,
    pub series_id: Option<i64>,
    pub series_title: Option<String>,
    pub title: String,
    pub file_path: String,
    pub file_format: String,
    pub file_size: Option<i64>,
    pub page_count: i64,
    pub sort_order: Option<i64>,
    pub author: Option<String>,
    pub genre: Option<String>,
    pub cover_thumb_path: Option<String>,
    pub last_read_page: Option<i64>,
    pub bookmark_count: i64,
    pub added_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComicCreate {
    pub series_id: Option<i64>,
    pub title: String,
    pub file_path: String,
    pub file_format: String,
    pub file_size: Option<i64>,
    pub page_count: i64,
    pub sort_order: Option<i64>,
    pub metadata_json: Option<String>,
}

// ─── Page ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Page {
    pub id: i64,
    pub comic_id: i64,
    pub page_number: i64,
    pub image_hash: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub file_size: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PageMetaDTO {
    pub id: i64,
    pub comic_id: i64,
    pub page_number: i64,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub image_hash: Option<String>,
}

// ─── OCR Region ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct OcrRegion {
    pub id: i64,
    pub page_id: i64,
    pub region_index: i64,
    pub bbox_x: f64,
    pub bbox_y: f64,
    pub bbox_width: f64,
    pub bbox_height: f64,
    pub original_text: String,
    pub confidence: Option<f64>,
    pub source_language: Option<String>,
    pub ocr_engine_version: String,
    pub created_at: String,
    pub updated_at: String,
}

// ─── Translation ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Translation {
    pub id: i64,
    pub ocr_region_id: i64,
    pub translated_text: String,
    pub target_language: String,
    pub model_used: String,
    pub confidence: Option<f64>,
    pub is_verified: bool,
    pub translated_at: String,
}

// ─── Translated Region (for reader UI) ────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslatedRegionDTO {
    pub region_id: i64,
    pub region_index: i64,
    pub bbox_x: f64,
    pub bbox_y: f64,
    pub bbox_width: f64,
    pub bbox_height: f64,
    pub original_text: String,
    pub translated_text: String,
    pub confidence: Option<f64>,
    pub is_verified: bool,
}

// ─── Bookmark ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Bookmark {
    pub id: i64,
    pub comic_id: i64,
    pub page_number: i64,
    pub label: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkCreate {
    pub comic_id: i64,
    pub page_number: i64,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkDTO {
    pub id: i64,
    pub comic_id: i64,
    pub page_number: i64,
    pub label: Option<String>,
    pub comic_title: Option<String>,
    pub created_at: String,
}

// ─── Reading History ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ReadingHistory {
    pub id: i64,
    pub comic_id: i64,
    pub last_page: i64,
    pub total_read_pages: i64,
    pub started_at: String,
    pub last_read_at: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryDTO {
    pub id: i64,
    pub comic_id: i64,
    pub comic_title: String,
    pub comic_cover: Option<String>,
    pub last_page: i64,
    pub total_pages: i64,
    pub progress_percent: f64,
    pub last_read_at: String,
    pub completed: bool,
}

// ─── Settings ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Setting {
    pub key: String,
    pub value: String,
    pub updated_at: String,
}

// ─── Cache Stats ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub ocr_cached_pages: i64,
    pub translation_cached_regions: i64,
    pub estimated_size_bytes: i64,
    pub extracted_pages_count: i64,
}

// ─── Search ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub comics: Vec<ComicDTO>,
    pub total: i64,
}

// ─── Import ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportProgress {
    pub completed: u32,
    pub total: u32,
    pub current_file: String,
    pub status: ImportStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImportStatus {
    Scanning,
    Processing,
    Complete,
    Error(String),
}

// ─── Processing Event ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingStatus {
    pub comic_id: i64,
    pub page_number: u32,
    pub status: ProcessingState,
    pub progress: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProcessingState {
    Queued,
    Ocr,
    Translating,
    Complete,
    Error(String),
}
