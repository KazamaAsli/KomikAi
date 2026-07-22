// ─── Comic Types ──────────────────────────────────────────────────────────

export interface ComicDTO {
  id: number;
  series_id: number | null;
  series_title: string | null;
  title: string;
  file_path: string;
  file_format: string;
  file_size: number | null;
  page_count: number;
  sort_order: number | null;
  author: string | null;
  genre: string | null;
  cover_thumb_path: string | null;
  is_favorite: boolean;
  file_hash: string | null;
  volume: string | null;
  chapter: string | null;
  language: string | null;
  last_read_page: number | null;
  bookmark_count: number;
  added_at: string;
  updated_at: string;
}

export interface ComicMetadataUpdate {
  title?: string | null;
  author?: string | null;
  genre?: string | null;
  volume?: string | null;
  chapter?: string | null;
  language?: string | null;
  series_id?: number | null;
}

export interface Series {
  id: number;
  title: string;
  author: string | null;
  genre: string | null;
  description: string | null;
  cover_path: string | null;
  created_at: string;
  updated_at: string;
}

export interface SeriesCreate {
  title: string;
  author?: string | null;
  genre?: string | null;
  description?: string | null;
}

// ─── Page Types ───────────────────────────────────────────────────────────

export interface PageMetaDTO {
  id: number;
  comic_id: number;
  page_number: number;
  width: number | null;
  height: number | null;
  image_hash: string | null;
}

export interface TranslatedRegionDTO {
  region_id: number;
  region_index: number;
  bbox_x: number;
  bbox_y: number;
  bbox_width: number;
  bbox_height: number;
  original_text: string;
  translated_text: string;
  confidence: number | null;
  is_verified: boolean;
}

// ─── Bookmark Types ───────────────────────────────────────────────────────

export interface Bookmark {
  id: number;
  comic_id: number;
  page_number: number;
  label: string | null;
  created_at: string;
  updated_at: string;
}

export interface BookmarkCreate {
  comic_id: number;
  page_number: number;
  label?: string | null;
}

export interface BookmarkDTO {
  id: number;
  comic_id: number;
  page_number: number;
  label: string | null;
  comic_title: string | null;
  created_at: string;
}

// ─── History Types ────────────────────────────────────────────────────────

export interface HistoryDTO {
  id: number;
  comic_id: number;
  comic_title: string;
  comic_cover: string | null;
  last_page: number;
  total_pages: number;
  progress_percent: number;
  last_read_at: string;
  completed: boolean;
}

// ─── Search Types ─────────────────────────────────────────────────────────

export interface SearchRequest {
  query: string;
  limit?: number;
  offset?: number;
}

export interface SearchResult {
  comics: ComicDTO[];
  total: number;
}

// ─── Settings Types ──────────────────────────────────────────────────────

export type SettingsMap = Record<string, string>;

// ─── Event Types ─────────────────────────────────────────────────────────

export interface ImportProgress {
  completed: number;
  total: number;
  current_file: string;
  status: 'Scanning' | 'Processing' | 'Complete' | 'Cancelled' | { Error: string };
  elapsed_secs?: number;
  estimated_remaining_secs?: number;
}

export interface DetailedImportProgress {
  comic_id?: number;
  source_path: string;
  total_pages: number;
  imported_pages: number;
  skipped_pages: number;
  corrupt_pages: number;
  current_file: string;
  status: 'Scanning' | 'Processing' | 'Complete' | 'Cancelled' | { Error: string };
  elapsed_secs: number;
  estimated_remaining_secs?: number;
  file_hash?: string;
}

export interface ImportHistoryDTO {
  id: number;
  source_path: string;
  comic_id?: number;
  comic_title?: string;
  file_hash?: string;
  file_format: string;
  total_pages: number;
  imported_pages: number;
  skipped_pages: number;
  corrupt_pages: number;
  file_size?: number;
  status: string;
  error_message?: string;
  started_at: string;
  finished_at?: string;
  created_at: string;
}

export interface ProcessingStatus {
  comic_id: number;
  page_number: number;
  status: 'Queued' | 'Ocr' | 'Translating' | 'Complete' | { Error: string };
  progress: number;
}

export type ProcessingState =
  | { type: 'queued' }
  | { type: 'ocr' }
  | { type: 'translating' }
  | { type: 'complete' }
  | { type: 'error'; message: string };

// ─── Cache Types ─────────────────────────────────────────────────────────

export interface CacheStats {
  ocr_cached_pages: number;
  translation_cached_regions: number;
  estimated_size_bytes: number;
  extracted_pages_count: number;
}
