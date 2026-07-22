use async_trait::async_trait;
use sqlx::SqlitePool;

use crate::error::AppResult;
use crate::models::*;

#[async_trait]
pub trait SearchService {
    async fn search(&self, query: &str, limit: i64, offset: i64) -> AppResult<SearchResult>;
}

pub struct SearchServiceImpl {
    db: SqlitePool,
}

impl SearchServiceImpl {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl SearchService for SearchServiceImpl {
    async fn search(&self, query: &str, limit: i64, offset: i64) -> AppResult<SearchResult> {
        let total: i64 =
            sqlx::query_scalar(r#"SELECT COUNT(*) FROM comics_fts WHERE comics_fts MATCH ?"#)
                .bind(query)
                .fetch_one(&self.db)
                .await
                .unwrap_or(0);

        let comics = sqlx::query_as::<_, ComicDTO>(
            r#"SELECT c.id, c.series_id, s.title as series_title, c.title, c.file_path,
                     c.file_format, c.file_size, c.page_count, c.sort_order,
                     json_extract(c.metadata_json, '$.author') as author,
                     json_extract(c.metadata_json, '$.genre') as genre,
                     c.cover_thumb_path, c.is_favorite, c.file_hash,
                     c.volume, c.chapter, c.language,
                     rh.last_page as last_read_page,
                     (SELECT COUNT(*) FROM bookmarks b WHERE b.comic_id = c.id) as bookmark_count,
                     c.added_at, c.updated_at
              FROM comics_fts fts
              JOIN comics c ON fts.rowid = c.id
              LEFT JOIN series s ON c.series_id = s.id
              LEFT JOIN reading_history rh ON c.id = rh.comic_id
              WHERE comics_fts MATCH ?
              ORDER BY rank
              LIMIT ? OFFSET ?"#,
        )
        .bind(query)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await?;

        Ok(SearchResult { comics, total })
    }
}
