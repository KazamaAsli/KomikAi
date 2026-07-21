use async_trait::async_trait;
use sqlx::SqlitePool;

use crate::error::AppResult;
use crate::models::*;

#[async_trait]
pub trait HistoryService {
    async fn get_recent(&self, limit: i64) -> AppResult<Vec<HistoryDTO>>;
    async fn get_history(&self, comic_id: i64) -> AppResult<Option<HistoryDTO>>;
    async fn update_progress(&self, comic_id: i64, page_number: i64) -> AppResult<()>;
}

pub struct HistoryServiceImpl {
    db: SqlitePool,
}

impl HistoryServiceImpl {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl HistoryService for HistoryServiceImpl {
    async fn get_recent(&self, limit: i64) -> AppResult<Vec<HistoryDTO>> {
        let history = sqlx::query_as::<_, HistoryDTO>(
            r#"SELECT rh.id, rh.comic_id, c.title as comic_title, c.cover_thumb_path as comic_cover,
                     rh.last_page, c.page_count as total_pages,
                     CASE WHEN c.page_count > 0 THEN CAST(rh.last_page AS REAL) / CAST(c.page_count AS REAL) * 100.0 ELSE 0.0 END as progress_percent,
                     rh.last_read_at, rh.completed
              FROM reading_history rh
              JOIN comics c ON rh.comic_id = c.id
              ORDER BY rh.last_read_at DESC
              LIMIT ?"#,
        )
        .bind(limit)
        .fetch_all(&self.db)
        .await?;
        Ok(history)
    }

    async fn get_history(&self, comic_id: i64) -> AppResult<Option<HistoryDTO>> {
        let history = sqlx::query_as::<_, HistoryDTO>(
            r#"SELECT rh.id, rh.comic_id, c.title as comic_title, c.cover_thumb_path as comic_cover,
                     rh.last_page, c.page_count as total_pages,
                     CASE WHEN c.page_count > 0 THEN CAST(rh.last_page AS REAL) / CAST(c.page_count AS REAL) * 100.0 ELSE 0.0 END as progress_percent,
                     rh.last_read_at, rh.completed
              FROM reading_history rh
              JOIN comics c ON rh.comic_id = c.id
              WHERE rh.comic_id = ?"#,
        )
        .bind(comic_id)
        .fetch_optional(&self.db)
        .await?;
        Ok(history)
    }

    async fn update_progress(&self, comic_id: i64, page_number: i64) -> AppResult<()> {
        let total_read: i64 = sqlx::query_scalar(
            r#"SELECT COUNT(DISTINCT page_number) FROM pages WHERE comic_id = ? AND page_number <= ?"#,
        )
        .bind(comic_id)
        .bind(page_number)
        .fetch_one(&self.db)
        .await
        .unwrap_or(0);

        let page_count: i64 = sqlx::query_scalar(
            "SELECT page_count FROM comics WHERE id = ?",
        )
        .bind(comic_id)
        .fetch_one(&self.db)
        .await
        .unwrap_or(0);

        let completed = page_number >= page_count;

        sqlx::query(
            r#"INSERT INTO reading_history (comic_id, last_page, total_read_pages, completed, last_read_at)
               VALUES (?, ?, ?, ?, datetime('now'))
               ON CONFLICT(comic_id) DO UPDATE SET
                   last_page = excluded.last_page,
                   total_read_pages = excluded.total_read_pages,
                   completed = excluded.completed,
                   last_read_at = excluded.last_read_at"#,
        )
        .bind(comic_id)
        .bind(page_number)
        .bind(total_read)
        .bind(completed)
        .execute(&self.db)
        .await?;

        Ok(())
    }
}

// Manual FromRow for HistoryDTO
impl sqlx::FromRow<'_, sqlx::sqlite::SqliteRow> for HistoryDTO {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, sqlx::Error> {
        use sqlx::Row;
        Ok(Self {
            id: row.try_get("id")?,
            comic_id: row.try_get("comic_id")?,
            comic_title: row.try_get("comic_title")?,
            comic_cover: row.try_get("comic_cover")?,
            last_page: row.try_get("last_page")?,
            total_pages: row.try_get("total_pages")?,
            progress_percent: row.try_get("progress_percent")?,
            last_read_at: row.try_get("last_read_at")?,
            completed: row.try_get("completed")?,
        })
    }
}
