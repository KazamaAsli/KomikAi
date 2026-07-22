use std::path::Path;

use tauri::State;

use crate::error::AppResult;
use crate::state::AppState;

/// Clean up old extracted page cache files beyond the max size
#[tauri::command]
pub async fn cleanup_cache(state: State<'_, AppState>, max_size_mb: Option<i64>) -> AppResult<u64> {
    let max_size = max_size_mb.unwrap_or(5120) as u64; // Default 5GB
    let cache_dir = &state.config.library_cache_dir;
    let mut cleaned = 0u64;

    if !cache_dir.exists() {
        return Ok(0);
    }

    // Walk through comic cache directories
    let entries = match std::fs::read_dir(cache_dir) {
        Ok(e) => e,
        Err(_) => return Ok(0),
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let pages_dir = path.join("pages");
        if !pages_dir.exists() {
            continue;
        }

        // Calculate size of pages directory
        let size = dir_size(&pages_dir);
        if size > max_size * 1024 * 1024 {
            // Clean up older cache files, keeping the first 5 most recent
            let mut files: Vec<_> = std::fs::read_dir(&pages_dir)
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| e.path().is_file())
                .collect();

            files.sort_by_key(|a| a.metadata().ok().and_then(|m| m.modified().ok()));

            // Remove oldest files if we have more than 5
            if files.len() > 5 {
                for old_file in files.iter().take(files.len() - 5) {
                    if std::fs::remove_file(old_file.path()).is_ok() {
                        cleaned += 1;
                    }
                }
            }
        }
    }

    tracing::info!("Cache cleanup: removed {} files", cleaned);
    Ok(cleaned)
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                total += entry.metadata().map(|m| m.len()).unwrap_or(0);
            } else if path.is_dir() {
                total += dir_size(&path);
            }
        }
    }
    total
}
