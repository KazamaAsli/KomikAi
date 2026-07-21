use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use sqlx::SqlitePool;
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};
use crate::models::*;
use crate::infrastructure::file_service::FileService;

#[async_trait]
pub trait LibraryService {
    /// List all comics with optional filters
    async fn list_comics(&self, series_id: Option<i64>, sort: Option<String>) -> AppResult<Vec<ComicDTO>>;

    /// Get a single comic by ID
    async fn get_comic(&self, id: i64) -> AppResult<ComicDTO>;

    /// Import a new comic from file/folder path
    async fn import_comic(&self, path: &Path, series_id: Option<i64>) -> AppResult<ComicDTO>;

    /// Delete a comic and all related data
    async fn delete_comic(&self, id: i64) -> AppResult<()>;

    /// Scan library directory for new/modified files
    async fn scan_library(&self, library_path: &Path) -> AppResult<Vec<ComicDTO>>;

    /// List all series
    async fn list_series(&self) -> AppResult<Vec<Series>>;

    /// Create a new series
    async fn create_series(&self, create: SeriesCreate) -> AppResult<Series>;

    /// Get comics belonging to a series
    async fn get_series_comics(&self, series_id: i64) -> AppResult<Vec<ComicDTO>>;
}

pub struct LibraryServiceImpl {
    db: SqlitePool,
    file_service: Arc<Mutex<FileService>>,
}

impl LibraryServiceImpl {
    pub fn new(db: SqlitePool) -> Self {
        Self {
            db,
            file_service: Arc::new(Mutex::new(FileService::new())),
        }
    }
}

#[async_trait]
impl LibraryService for LibraryServiceImpl {
    async fn list_comics(&self, series_id: Option<i64>, sort: Option<String>) -> AppResult<Vec<ComicDTO>> {
        let sort_column = match sort.as_deref() {
            Some("title") => "c.title",
            Some("recent") => "c.updated_at",
            Some("added") => "c.added_at",
            _ => "c.title",
        };

        let query_str = format!(
            r#"SELECT c.id, c.series_id, s.title as series_title, c.title, c.file_path,
                     c.file_format, c.file_size, c.page_count, c.sort_order,
                     json_extract(c.metadata_json, '$.author') as author,
                     json_extract(c.metadata_json, '$.genre') as genre,
                     c.cover_thumb_path, rh.last_page as last_read_page,
                     (SELECT COUNT(*) FROM bookmarks b WHERE b.comic_id = c.id) as bookmark_count,
                     c.added_at, c.updated_at
              FROM comics c
              LEFT JOIN series s ON c.series_id = s.id
              LEFT JOIN reading_history rh ON c.id = rh.comic_id
              WHERE (?1 IS NULL OR c.series_id = ?1)
              ORDER BY {}"#,
            sort_column
        );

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
                     c.cover_thumb_path, rh.last_page as last_read_page,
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
        let canonical_path = std::fs::canonicalize(path)
            .map_err(|e| AppError::FileNotFound(format!("Cannot access path {}: {}", path.display(), e)))?;

        let file_path_str = canonical_path.to_string_lossy().to_string();

        // Check for duplicates
        let existing = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM comics WHERE file_path = ?",
        )
        .bind(&file_path_str)
        .fetch_optional(&self.db)
        .await?;

        if let Some(existing_id) = existing {
            return self.get_comic(existing_id).await;
        }

        // Detect format
        let file_format = if canonical_path.is_dir() {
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
        let pages = file_service.scan_pages(&canonical_path, &file_format).await?;
        drop(file_service);

        let page_count = pages.len() as i64;

        // Infer title from filename
        let title = Self::infer_title(&canonical_path, &file_format);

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
            file_format,
            file_size,
            page_count,
            sort_order: None,
            metadata_json: Some(metadata.to_string()),
        };

        // Use transaction
        let mut tx = self.db.begin().await?;

        let comic_id = sqlx::query_scalar::<_, i64>(
            r#"INSERT INTO comics (series_id, title, file_path, file_format, file_size, page_count, sort_order, metadata_json)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?)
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
            return Err(AppError::FileNotFound(library_path.to_string_lossy().to_string()));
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
        self.list_comics(Some(series_id), Some("sort_order".to_string())).await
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
            last_read_page: row.try_get("last_read_page")?,
            bookmark_count: row.try_get::<Option<i64>, _>("bookmark_count")?.unwrap_or(0),
            added_at: row.try_get("added_at")?,
            updated_at: row.try_get("updated_at")?,
        })
    }
}
