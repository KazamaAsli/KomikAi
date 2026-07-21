use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::SqlitePool;

use crate::error::AppResult;
use crate::models::Setting;

#[async_trait]
pub trait SettingsService {
    /// Get all settings as a map
    async fn get_all(&self) -> AppResult<HashMap<String, String>>;

    /// Get a single setting value by key
    async fn get(&self, key: &str) -> AppResult<Option<String>>;

    /// Set a setting value
    async fn set(&self, key: &str, value: &str) -> AppResult<()>;
}

pub struct SettingsServiceImpl {
    db: SqlitePool,
}

impl SettingsServiceImpl {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl SettingsService for SettingsServiceImpl {
    async fn get_all(&self) -> AppResult<HashMap<String, String>> {
        let settings = sqlx::query_as::<_, Setting>("SELECT * FROM settings")
            .fetch_all(&self.db)
            .await?;

        let map = settings.into_iter().map(|s| (s.key, s.value)).collect();
        Ok(map)
    }

    async fn get(&self, key: &str) -> AppResult<Option<String>> {
        let value = sqlx::query_scalar::<_, String>(
            "SELECT value FROM settings WHERE key = ?",
        )
        .bind(key)
        .fetch_optional(&self.db)
        .await?;

        Ok(value)
    }

    async fn set(&self, key: &str, value: &str) -> AppResult<()> {
        sqlx::query(
            r#"INSERT INTO settings (key, value, updated_at) VALUES (?, ?, datetime('now'))
               ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at"#,
        )
        .bind(key)
        .bind(value)
        .execute(&self.db)
        .await?;

        Ok(())
    }
}
