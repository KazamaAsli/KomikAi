use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use sqlx::SqlitePool;
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};
use crate::infrastructure::file_service::FileService;
use crate::infrastructure::thumbnail;
use crate::models::*;

#[async_trait]
pub trait LibraryService {
    /// List all comics with optional filters
    async fn list_comics(
        &self,
        series_id: Option<i64>,
        sort: Option<String>,
        favorites_only: Option<bool>,
    ) -> AppResult<Vec<ComicDTO>>;

    /// Get a single comic by ID
    async fn get_comic(&self, id: i64) -> AppResult<ComicDTO>;

    /// Import a new comic from file/folder path
    async fn import_comic(&self, path: &Path, series_id: Option<i64>) -> AppResult<ComicDTO>;

    /// Delete a comic and all related data
    async fn delete_comic(&self, id: i64) -> AppResult<()>;

    /// Scan library directory for new/modified files
    async fn scan_library(&self, library_path: &Path) -> AppResult<Vec<ComicDTO>>;

    /// Rescan library: update existing comics if changed, add new ones
    async fn rescan_library(&self, library_path: &Path) -> AppResult<Vec<ComicDTO>>;

    /// Toggle favorite status for a comic
    async fn toggle_favorite(&self, comic_id: i64) -> AppResult<bool>;

    /// List all series
    async fn list_series(&self) -> AppResult<Vec<Series>>;

    /// Create a new series
    async fn create_series(&self, create: SeriesCreate) -> AppResult<Series>;

    /// Get comics belonging to a series
    async fn get_series_comics(&self, series_id: i64) -> AppResult<Vec<ComicDTO>>;

    /// Update comic metadata
    async fn update_metadata(
        &self,
        comic_id: i64,
        update: ComicMetadataUpdate,
    ) -> AppResult<ComicDTO>;
}

pub struct LibraryServiceImpl {
    db: SqlitePool,
    cache_dir: std::path::PathBuf,
    file_service: Arc<Mutex<FileService>>,
}

impl LibraryServiceImpl {
    pub fn new(db: SqlitePool, cache_dir: std::path::PathBuf) -> Self {
        Self {
            db,
            cache_dir,
            file_service: Arc::new(Mutex::new(FileService::new())),
        }
    }
}

#[async_trait]
impl LibraryService for LibraryServiceImpl {
    async fn list_comics(
        &self,
        series_id: Option<i64>,
        sort: Option<String>,
        favorites_only: Option<bool>,
    ) -> AppResult<Vec<ComicDTO>> {
        let sort_column = match sort.as_deref() {
            Some("title") => "c.title",
            Some("recent") => "c.updated_at",
            Some("added") => "c.added_at",
            Some("sort_order") => "c.sort_order",
            Some("favorites") => "c.is_favorite DESC, c.title",
            _ => "c.title",
        };

        let filter_favorites = favorites_only.unwrap_or(false);

        let query_str = if filter_favorites {
            format!(
                r#"SELECT c.id, c.series_id, s.title as series_title, c.title, c.file_path,
                         c.file_format, c.file_size, c.page_count, c.sort_order,
                         json_extract(c.metadata_json, '$.author') as author,
                         json_extract(c.metadata_json, '$.genre') as genre,
                         c.cover_thumb_path, c.is_favorite, c.file_hash,
                         c.volume, c.chapter, c.language,
                         rh.last_page as last_read_page,
                         (SELECT COUNT(*) FROM bookmarks b WHERE b.comic_id = c.id) as bookmark_count,
                         c.added_at, c.updated_at
                  FROM comics c
                  LEFT JOIN series s ON c.series_id = s.id
                  LEFT JOIN reading_history rh ON c.id = rh.comic_id
                  WHERE (?1 IS NULL OR c.series_id = ?1) AND c.is_favorite = 1
                  ORDER BY {}"#,
                sort_column
            )
        } else {
            format!(
                r#"SELECT c.id, c.series_id, s.title as series_title, c.title, c.file_path,
                         c.file_format, c.file_size, c.page_count, c.sort_order,
                         json_extract(c.metadata_json, '$.author') as author,
                         json_extract(c.metadata_json, '$.genre') as genre,
                         c.cover_thumb_path, c.is_favorite, c.file_hash,
                         c.volume, c.chapter, c.language,
                         rh.last_page as last_read_page,
                         (SELECT COUNT(*) FROM bookmarks b WHERE b.comic_id = c.id) as bookmark_count,
                         c.added_at, c.updated_at
                  FROM comics c
                  LEFT JOIN series s ON c.series_id = s.id
                  LEFT JOIN reading_history rh ON c.id = rh.comic_id
                  WHERE (?1 IS NULL OR c.series_id = ?1)
                  ORDER BY {}"#,
                sort_column
            )
        };

        let comics: Vec<ComicDTO> = sqlx::query_as::<_, ComicDTO>(&query_str)
            .bind(series_id)
            .fetch_all(&self.db)
            .await?;

        Ok(comics)
    }

    async fn get_comic(&self, id: i64) -> AppResult<ComicDTO> {
        let comic = sqlx::query_as::<_, ComicDTO>(
            r#"SELECT c.id, c.series_id, s.title as series_title, c.title, c.file_path,
                     c.file_format, c.file_size, c.page_count, c.sort_order,
                     json_extract(c.metadata_json, '$.author') as author,
                     json_extract(c.metadata_json, '$.genre') as genre,
                     c.cover_thumb_path, c.is_favorite, c.file_hash,
                     c.volume, c.chapter, c.language,
                     rh.last_page as last_read_page,
                     (SELECT COUNT(*) FROM bookmarks b WHERE b.comic_id = c.id) as bookmark_count,
                     c.added_at, c.updated_at
              FROM comics c
              LEFT JOIN series s ON c.series_id = s.id
              LEFT JOIN reading_history rh ON c.id = rh.comic_id
              WHERE c.id = ?"#,
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?
        .ok_or(AppError::ComicNotFound(id))?;

        Ok(comic)
    }

    async fn import_comic(&self, path: &Path, series_id: Option<i64>) -> AppResult<ComicDTO> {
        let canonical_path = std::fs::canonicalize(path).map_err(|e| {
            AppError::FileNotFound(format!("Cannot access path {}: {}", path.display(), e))
        })?;

        let file_path_str = canonical_path.to_string_lossy().to_string();

        // Check for duplicates
        let existing = sqlx::query_scalar::<_, i64>("SELECT id FROM comics WHERE file_path = ?")
            .bind(&file_path_str)
            .fetch_optional(&self.db)
            .await?;

        if let Some(existing_id) = existing {
            return self.get_comic(existing_id).await;
        }

        // Detect format
        let file_format_str = if canonical_path.is_dir() {
            "folder".to_string()
        } else {
            match canonical_path.extension().and_then(|e| e.to_str()) {
                Some("cbz") => "cbz".to_string(),
                Some("cbr") => "cbr".to_string(),
                Some("pdf") => "pdf".to_string(),
                Some("zip") => "cbz".to_string(),
                _ => return Err(AppError::UnsupportedFormat(file_path_str)),
            }
        };

        let file_size = if canonical_path.is_file() {
            Some(std::fs::metadata(&canonical_path)?.len() as i64)
        } else {
            None
        };

        // Extract pages info
        let file_service = self.file_service.lock().await;
        let pages = file_service
            .scan_pages(&canonical_path, &file_format_str)
            .await?;
        drop(file_service);

        let page_count = pages.len() as i64;

        // Infer title from filename
        let title = Self::infer_title(&canonical_path, &file_format_str);

        // Compute file hash for dedup/cache invalidation
        let file_hash = if canonical_path.is_file() {
            thumbnail::compute_file_hash(&canonical_path).ok()
        } else {
            None
        };

        let metadata = serde_json::json!({
            "author": null,
            "genre": null,
            "artist": null,
            "year": null,
        });

        let comic_create = ComicCreate {
            series_id,
            title,
            file_path: file_path_str,
            file_format: file_format_str.clone(),
            file_size,
            page_count,
            sort_order: None,
            metadata_json: Some(metadata.to_string()),
            file_hash,
            volume: None,
            chapter: None,
            language: Some("ja".to_string()),
        };

        // Use transaction
        let mut tx = self.db.begin().await?;

        let comic_id: i64 = sqlx::query_scalar(
            r#"INSERT INTO comics (series_id, title, file_path, file_format, file_size, page_count, sort_order, metadata_json, file_hash, volume, chapter, language)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
               RETURNING id"#,
        )
        .bind(comic_create.series_id)
        .bind(&comic_create.title)
        .bind(&comic_create.file_path)
        .bind(&comic_create.file_format)
        .bind(comic_create.file_size)
        .bind(comic_create.page_count)
        .bind(comic_create.sort_order)
        .bind(&comic_create.metadata_json)
        .bind(&comic_create.file_hash)
        .bind(&comic_create.volume)
        .bind(&comic_create.chapter)
        .bind(&comic_create.language)
        .fetch_one(&mut *tx)
        .await?;

        // Insert pages
        for (i, page) in pages.iter().enumerate() {
            sqlx::query(
                r#"INSERT INTO pages (comic_id, page_number, width, height, file_size)
                   VALUES (?, ?, ?, ?, ?)"#,
            )
            .bind(comic_id)
            .bind((i + 1) as i64)
            .bind(page.width)
            .bind(page.height)
            .bind(page.file_size)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        // Generate thumbnail from first page
        let comic_dir = self.cache_dir.join(comic_id.to_string());
        let thumb_path = comic_dir.join("thumb.jpg");
        if !thumb_path.exists() {
            // Extract first page and generate thumbnail
            if let Ok(first_page_path) =
                crate::infrastructure::file_service::extract_page_from_archive(
                    &canonical_path,
                    &file_format_str,
                    1,
                    &comic_dir.join("pages").join("001.jpg"),
                )
                .await
            {
                if let Ok(thumb) = thumbnail::generate_thumbnail(&first_page_path, &thumb_path) {
                    let thumb_str = thumb.to_string_lossy().to_string();
                    let _ = sqlx::query("UPDATE comics SET cover_thumb_path = ? WHERE id = ?")
                        .bind(&thumb_str)
                        .bind(comic_id)
                        .execute(&self.db)
                        .await;
                }
            }
        }

        self.get_comic(comic_id).await
    }

    async fn delete_comic(&self, id: i64) -> AppResult<()> {
        let result = sqlx::query("DELETE FROM comics WHERE id = ?")
            .bind(id)
            .execute(&self.db)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::ComicNotFound(id));
        }

        Ok(())
    }

    async fn scan_library(&self, library_path: &Path) -> AppResult<Vec<ComicDTO>> {
        let mut imported = Vec::new();

        if !library_path.exists() {
            return Err(AppError::FileNotFound(
                library_path.to_string_lossy().to_string(),
            ));
        }

        let entries = std::fs::read_dir(library_path)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            // Skip hidden files and non-comic files
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with('.'))
                .unwrap_or(false)
            {
                continue;
            }

            let is_comic = path.is_dir()
                || path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| matches!(e, "cbz" | "cbr" | "pdf" | "zip"))
                    .unwrap_or(false);

            if is_comic {
                match self.import_comic(&path, None).await {
                    Ok(comic) => imported.push(comic),
                    Err(e) => tracing::warn!("Failed to import {}: {}", path.display(), e),
                }
            }
        }

        Ok(imported)
    }

    async fn list_series(&self) -> AppResult<Vec<Series>> {
        let series = sqlx::query_as::<_, Series>("SELECT * FROM series ORDER BY title")
            .fetch_all(&self.db)
            .await?;
        Ok(series)
    }

    async fn create_series(&self, create: SeriesCreate) -> AppResult<Series> {
        let series = sqlx::query_as::<_, Series>(
            r#"INSERT INTO series (title, author, genre, description)
               VALUES (?, ?, ?, ?)
               RETURNING *"#,
        )
        .bind(&create.title)
        .bind(&create.author)
        .bind(&create.genre)
        .bind(&create.description)
        .fetch_one(&self.db)
        .await?;

        Ok(series)
    }

    async fn get_series_comics(&self, series_id: i64) -> AppResult<Vec<ComicDTO>> {
        self.list_comics(Some(series_id), Some("sort_order".to_string()), None)
            .await
    }

    async fn toggle_favorite(&self, comic_id: i64) -> AppResult<bool> {
        // Get current favorite status
        let current: Option<bool> =
            sqlx::query_scalar("SELECT is_favorite FROM comics WHERE id = ?")
                .bind(comic_id)
                .fetch_optional(&self.db)
                .await?;

        match current {
            None => Err(AppError::ComicNotFound(comic_id)),
            Some(is_fav) => {
                let new_val = !is_fav;
                sqlx::query(
                    "UPDATE comics SET is_favorite = ?, updated_at = datetime('now') WHERE id = ?",
                )
                .bind(new_val as i64)
                .bind(comic_id)
                .execute(&self.db)
                .await?;
                Ok(new_val)
            }
        }
    }

    async fn rescan_library(&self, library_path: &Path) -> AppResult<Vec<ComicDTO>> {
        let mut imported = Vec::new();

        if !library_path.exists() {
            return Err(AppError::FileNotFound(
                library_path.to_string_lossy().to_string(),
            ));
        }

        let entries = std::fs::read_dir(library_path)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with('.'))
                .unwrap_or(false)
            {
                continue;
            }

            let is_comic = path.is_dir()
                || path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| matches!(e, "cbz" | "cbr" | "pdf" | "zip"))
                    .unwrap_or(false);

            if !is_comic {
                continue;
            }

            let canonical_path = match std::fs::canonicalize(&path) {
                Ok(p) => p,
                Err(_) => continue,
            };
            let file_path_str = canonical_path.to_string_lossy().to_string();

            // Check if already in database
            let existing =
                sqlx::query_scalar::<_, i64>("SELECT id FROM comics WHERE file_path = ?")
                    .bind(&file_path_str)
                    .fetch_optional(&self.db)
                    .await?;

            match existing {
                Some(_) => {
                    // Already exists, skip (could check hash for updates)
                    tracing::debug!("Skipping already imported: {}", path.display());
                }
                None => {
                    // New comic, import it
                    match self.import_comic(&path, None).await {
                        Ok(comic) => imported.push(comic),
                        Err(e) => tracing::warn!("Failed to import {}: {}", path.display(), e),
                    }
                }
            }
        }

        Ok(imported)
    }

    async fn update_metadata(
        &self,
        comic_id: i64,
        update: ComicMetadataUpdate,
    ) -> AppResult<ComicDTO> {
        // Get current comic to merge metadata
        let current = sqlx::query_as::<_, Comic>("SELECT * FROM comics WHERE id = ?")
            .bind(comic_id)
            .fetch_optional(&self.db)
            .await?
            .ok_or(AppError::ComicNotFound(comic_id))?;

        // Parse existing metadata JSON
        let mut metadata: serde_json::Value = current
            .metadata_json
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| serde_json::json!({}));

        if let Some(title) = &update.title {
            sqlx::query("UPDATE comics SET title = ?, updated_at = datetime('now') WHERE id = ?")
                .bind(title)
                .bind(comic_id)
                .execute(&self.db)
                .await?;
        }

        if let Some(val) = &update.author {
            metadata["author"] = serde_json::json!(val);
        }
        if let Some(val) = &update.genre {
            metadata["genre"] = serde_json::json!(val);
        }

        if let Some(val) = &update.volume {
            sqlx::query("UPDATE comics SET volume = ?, updated_at = datetime('now') WHERE id = ?")
                .bind(val)
                .bind(comic_id)
                .execute(&self.db)
                .await?;
        }

        if let Some(val) = &update.chapter {
            sqlx::query("UPDATE comics SET chapter = ?, updated_at = datetime('now') WHERE id = ?")
                .bind(val)
                .bind(comic_id)
                .execute(&self.db)
                .await?;
        }

        if let Some(val) = &update.language {
            sqlx::query(
                "UPDATE comics SET language = ?, updated_at = datetime('now') WHERE id = ?",
            )
            .bind(val)
            .bind(comic_id)
            .execute(&self.db)
            .await?;
        }

        if let Some(series_id_val) = &update.series_id {
            sqlx::query(
                "UPDATE comics SET series_id = ?, updated_at = datetime('now') WHERE id = ?",
            )
            .bind(*series_id_val)
            .bind(comic_id)
            .execute(&self.db)
            .await?;
        }

        // Update metadata_json
        sqlx::query(
            "UPDATE comics SET metadata_json = ?, updated_at = datetime('now') WHERE id = ?",
        )
        .bind(serde_json::to_string(&metadata)?)
        .bind(comic_id)
        .execute(&self.db)
        .await?;

        self.get_comic(comic_id).await
    }
}

impl LibraryServiceImpl {
    fn infer_title(path: &Path, format: &str) -> String {
        match format {
            "folder" => path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Unknown".to_string()),
            _ => path
                .file_stem()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Unknown".to_string()),
        }
    }
}

// Manual FromRow implementations for ComicDTO since it has computed columns
// We'll use a manual approach
impl sqlx::FromRow<'_, sqlx::sqlite::SqliteRow> for ComicDTO {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, sqlx::Error> {
        use sqlx::Row;
        Ok(Self {
            id: row.try_get("id")?,
            series_id: row.try_get("series_id")?,
            series_title: row.try_get("series_title")?,
            title: row.try_get("title")?,
            file_path: row.try_get("file_path")?,
            file_format: row.try_get("file_format")?,
            file_size: row.try_get("file_size")?,
            page_count: row.try_get("page_count")?,
            sort_order: row.try_get("sort_order")?,
            author: row.try_get("author")?,
            genre: row.try_get("genre")?,
            cover_thumb_path: row.try_get("cover_thumb_path")?,
            is_favorite: row
                .try_get::<Option<bool>, _>("is_favorite")?
                .unwrap_or(false),
            file_hash: row.try_get("file_hash")?,
            volume: row.try_get("volume")?,
            chapter: row.try_get("chapter")?,
            language: row.try_get("language")?,
            last_read_page: row.try_get("last_read_page")?,
            bookmark_count: row
                .try_get::<Option<i64>, _>("bookmark_count")?
                .unwrap_or(0),
            added_at: row.try_get("added_at")?,
            updated_at: row.try_get("updated_at")?,
        })
    }
}
