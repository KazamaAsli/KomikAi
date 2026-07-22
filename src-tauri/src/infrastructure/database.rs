use sqlx::SqlitePool;

use crate::error::AppResult;

/// Check if a comic exists by ID
pub async fn comic_exists(db: &SqlitePool, id: i64) -> AppResult<bool> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM comics WHERE id = ?)")
        .bind(id)
        .fetch_one(db)
        .await?;
    Ok(exists)
}

/// Get total count of comics in library
pub async fn comic_count(db: &SqlitePool) -> AppResult<i64> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM comics")
        .fetch_one(db)
        .await?;
    Ok(count)
}

/// Get cache statistics
pub async fn cache_stats(db: &SqlitePool) -> AppResult<crate::models::CacheStats> {
    let ocr_cached: i64 = sqlx::query_scalar("SELECT COUNT(DISTINCT page_id) FROM ocr_regions")
        .fetch_one(db)
        .await
        .unwrap_or(0);

    let translation_cached: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM translations")
        .fetch_one(db)
        .await
        .unwrap_or(0);

    let extracted_pages: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM pages WHERE image_hash IS NOT NULL")
            .fetch_one(db)
            .await
            .unwrap_or(0);

    Ok(crate::models::CacheStats {
        ocr_cached_pages: ocr_cached,
        translation_cached_regions: translation_cached,
        estimated_size_bytes: 0, // Would need filesystem check
        extracted_pages_count: extracted_pages,
    })
}

/// Clear all cached OCR and translation data
pub async fn clear_all_cache(db: &SqlitePool) -> AppResult<u64> {
    let result = sqlx::query("DELETE FROM translations").execute(db).await?;
    let ocr_result = sqlx::query("DELETE FROM ocr_regions").execute(db).await?;
    Ok(result.rows_affected() + ocr_result.rows_affected())
}

/// Clear cache for a specific comic
pub async fn clear_comic_cache(db: &SqlitePool, comic_id: i64) -> AppResult<u64> {
    let result = sqlx::query(
        r#"DELETE FROM translations WHERE ocr_region_id IN (
            SELECT id FROM ocr_regions WHERE page_id IN (
                SELECT id FROM pages WHERE comic_id = ?
            )
        )"#,
    )
    .bind(comic_id)
    .execute(db)
    .await?;

    let ocr_result = sqlx::query(
        r#"DELETE FROM ocr_regions WHERE page_id IN (
            SELECT id FROM pages WHERE comic_id = ?
        )"#,
    )
    .bind(comic_id)
    .execute(db)
    .await?;

    Ok(result.rows_affected() + ocr_result.rows_affected())
}
