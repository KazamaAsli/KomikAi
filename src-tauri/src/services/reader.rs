use std::path::{Path, PathBuf};

use async_trait::async_trait;
use sqlx::SqlitePool;

use crate::error::{AppError, AppResult};
use crate::models::*;

#[async_trait]
pub trait ReaderService {
    /// Get all pages metadata for a comic
    async fn get_pages_metadata(&self, comic_id: i64) -> AppResult<Vec<PageMetaDTO>>;

    /// Get page image path (extracts if not cached)
    async fn get_page_image(&self, comic_id: i64, page_number: u32) -> AppResult<PathBuf>;

    /// Get specific page metadata
    async fn get_page(&self, comic_id: i64, page_number: u32) -> AppResult<PageMetaDTO>;
}

pub struct ReaderServiceImpl {
    db: SqlitePool,
    cache_dir: PathBuf,
}

impl ReaderServiceImpl {
    pub fn new(db: SqlitePool, cache_dir: PathBuf) -> Self {
        Self { db, cache_dir }
    }
}

#[async_trait]
impl ReaderService for ReaderServiceImpl {
    async fn get_pages_metadata(&self, comic_id: i64) -> AppResult<Vec<PageMetaDTO>> {
        let pages = sqlx::query_as::<_, PageMetaDTO>(
            r#"SELECT id, comic_id, page_number, width, height, image_hash
               FROM pages WHERE comic_id = ? ORDER BY page_number"#,
        )
        .bind(comic_id)
        .fetch_all(&self.db)
        .await?;

        if pages.is_empty() {
            return Err(AppError::PageNotFound {
                comic_id,
                page_number: 0,
            });
        }

        Ok(pages)
    }

    async fn get_page_image(&self, comic_id: i64, page_number: u32) -> AppResult<PathBuf> {
        // Check cache first
        let cache_path = self
            .cache_dir
            .join(comic_id.to_string())
            .join("pages")
            .join(format!("{:03}.jpg", page_number));

        if cache_path.exists() {
            return Ok(cache_path);
        }

        // Need to extract from archive - get comic info
        let comic = sqlx::query_as::<_, Comic>(
            "SELECT * FROM comics WHERE id = ?",
        )
        .bind(comic_id)
        .fetch_optional(&self.db)
        .await?
        .ok_or(AppError::ComicNotFound(comic_id))?;

        let comic_path = Path::new(&comic.file_path);

        // Extract page
        let extracted = crate::infrastructure::file_service::extract_page_from_archive(
            comic_path,
            &comic.file_format,
            page_number,
            &cache_path,
        )
        .await?;

        Ok(extracted)
    }

    async fn get_page(&self, comic_id: i64, page_number: u32) -> AppResult<PageMetaDTO> {
        let page = sqlx::query_as::<_, PageMetaDTO>(
            r#"SELECT id, comic_id, page_number, width, height, image_hash
               FROM pages WHERE comic_id = ? AND page_number = ?"#,
        )
        .bind(comic_id)
        .bind(page_number as i64)
        .fetch_optional(&self.db)
        .await?
        .ok_or(AppError::PageNotFound {
            comic_id,
            page_number,
        })?;

        Ok(page)
    }
}
