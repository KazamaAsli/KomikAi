use async_trait::async_trait;
use sqlx::SqlitePool;

use crate::error::AppResult;
use crate::models::*;

#[async_trait]
pub trait BookmarkService {
    async fn get_bookmarks(&self, comic_id: i64) -> AppResult<Vec<BookmarkDTO>>;
    async fn get_all_bookmarks(&self) -> AppResult<Vec<BookmarkDTO>>;
    async fn add_bookmark(&self, create: BookmarkCreate) -> AppResult<Bookmark>;
    async fn remove_bookmark(&self, bookmark_id: i64) -> AppResult<()>;
    async fn update_bookmark_label(&self, bookmark_id: i64, label: Option<String>)
        -> AppResult<()>;
}

pub struct BookmarkServiceImpl {
    db: SqlitePool,
}

impl BookmarkServiceImpl {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl BookmarkService for BookmarkServiceImpl {
    async fn get_bookmarks(&self, comic_id: i64) -> AppResult<Vec<BookmarkDTO>> {
        let bookmarks = sqlx::query_as::<_, BookmarkDTO>(
            r#"SELECT b.id, b.comic_id, b.page_number, b.label, c.title as comic_title, b.created_at
               FROM bookmarks b
               JOIN comics c ON b.comic_id = c.id
               WHERE b.comic_id = ?
               ORDER BY b.page_number"#,
        )
        .bind(comic_id)
        .fetch_all(&self.db)
        .await?;
        Ok(bookmarks)
    }

    async fn get_all_bookmarks(&self) -> AppResult<Vec<BookmarkDTO>> {
        let bookmarks = sqlx::query_as::<_, BookmarkDTO>(
            r#"SELECT b.id, b.comic_id, b.page_number, b.label, c.title as comic_title, b.created_at
               FROM bookmarks b
               JOIN comics c ON b.comic_id = c.id
               ORDER BY b.created_at DESC
               LIMIT 100"#,
        )
        .fetch_all(&self.db)
        .await?;
        Ok(bookmarks)
    }

    async fn add_bookmark(&self, create: BookmarkCreate) -> AppResult<Bookmark> {
        let bookmark = sqlx::query_as::<_, Bookmark>(
            r#"INSERT INTO bookmarks (comic_id, page_number, label)
               VALUES (?, ?, ?)
               ON CONFLICT(comic_id, page_number) DO UPDATE SET label = excluded.label, updated_at = datetime('now')
               RETURNING *"#,
        )
        .bind(create.comic_id)
        .bind(create.page_number)
        .bind(&create.label)
        .fetch_one(&self.db)
        .await?;
        Ok(bookmark)
    }

    async fn remove_bookmark(&self, bookmark_id: i64) -> AppResult<()> {
        sqlx::query("DELETE FROM bookmarks WHERE id = ?")
            .bind(bookmark_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn update_bookmark_label(
        &self,
        bookmark_id: i64,
        label: Option<String>,
    ) -> AppResult<()> {
        sqlx::query("UPDATE bookmarks SET label = ?, updated_at = datetime('now') WHERE id = ?")
            .bind(label)
            .bind(bookmark_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

// Manual FromRow for BookmarkDTO with JOIN
impl sqlx::FromRow<'_, sqlx::sqlite::SqliteRow> for BookmarkDTO {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, sqlx::Error> {
        use sqlx::Row;
        Ok(Self {
            id: row.try_get("id")?,
            comic_id: row.try_get("comic_id")?,
            page_number: row.try_get("page_number")?,
            label: row.try_get("label")?,
            comic_title: row.try_get("comic_title")?,
            created_at: row.try_get("created_at")?,
        })
    }
}
