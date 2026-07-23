use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use image::GenericImageView;
use rayon::prelude::*;
use sqlx::SqlitePool;
use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

use crate::error::{AppError, AppResult};
use crate::infrastructure::file_service;
use crate::infrastructure::thumbnail;
use crate::models::*;

// ─── Constants ────────────────────────────────────────────────────────────

const SUPPORTED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "avif", "bmp"];

// ─── Trait ────────────────────────────────────────────────────────────────

#[async_trait]
pub trait ImportEngineService: Send + Sync {
    /// Batch import a folder containing image files (each folder = 1 comic)
    async fn batch_import_folder(
        &self,
        app_handle: AppHandle,
        path: String,
        series_id: Option<i64>,
        cancel_flag: Arc<AtomicBool>,
    ) -> AppResult<Vec<ComicDTO>>;

    /// Batch import a CBZ archive
    async fn batch_import_cbz(
        &self,
        app_handle: AppHandle,
        path: String,
        series_id: Option<i64>,
        cancel_flag: Arc<AtomicBool>,
    ) -> AppResult<Vec<ComicDTO>>;

    /// Get import history
    async fn get_import_history(&self, limit: i64) -> AppResult<Vec<ImportHistoryDTO>>;

    /// Cancel current import
    fn cancel_import(&self);
}

// ─── Implementation ──────────────────────────────────────────────────────

pub struct ImportEngineServiceImpl {
    db: SqlitePool,
    cache_dir: PathBuf,
}

impl ImportEngineServiceImpl {
    pub fn new(db: SqlitePool, cache_dir: PathBuf) -> Self {
        Self { db, cache_dir }
    }

    /// Emit detailed import progress via Tauri events
    fn emit_progress(
        &self,
        app_handle: &AppHandle,
        source_path: &str,
        total: u32,
        imported: u32,
        skipped: u32,
        corrupt: u32,
        current_file: &str,
        status: &ImportStatus,
        elapsed: f64,
        comic_id: Option<i64>,
        file_hash: Option<String>,
    ) {
        let estimated_remaining = match status {
            ImportStatus::Processing if imported > 0 && total > imported => {
                let rate = imported as f64 / elapsed.max(0.1);
                let remaining = (total.saturating_sub(imported)) as f64 / rate;
                Some(remaining)
            }
            _ => None,
        };

        let _ = app_handle.emit(
            "import:progress",
            &DetailedImportProgress {
                comic_id,
                source_path: source_path.to_string(),
                total_pages: total,
                imported_pages: imported,
                skipped_pages: skipped,
                corrupt_pages: corrupt,
                current_file: current_file.to_string(),
                status: status.clone(),
                elapsed_secs: elapsed,
                estimated_remaining_secs: estimated_remaining,
                file_hash,
            },
        );
    }

    /// Validate file extension against supported image types
    fn is_supported_image(ext: &str) -> bool {
        SUPPORTED_EXTENSIONS.contains(&ext)
    }

    /// Get image dimensions and compute hash for a page file
    fn process_page_file(page_path: &Path) -> AppResult<(u32, u32, String)> {
        let hash = thumbnail::compute_file_hash(page_path)?;
        let img = image::open(page_path).map_err(|e| {
            AppError::InternalError(format!("Corrupt image {}: {}", page_path.display(), e))
        })?;
        let (w, h) = img.dimensions();
        Ok((w, h, hash))
    }

    /// Generate thumbnail for a comic from its first page
    fn generate_comic_thumbnail(
        comic_id: i64,
        cache_dir: &Path,
        first_page_path: &Path,
    ) -> AppResult<Option<String>> {
        let comic_dir = cache_dir.join(comic_id.to_string());
        let thumb_path = comic_dir.join("thumb.jpg");

        if thumb_path.exists() {
            return Ok(Some(thumb_path.to_string_lossy().to_string()));
        }

        match thumbnail::generate_thumbnail(first_page_path, &thumb_path) {
            Ok(path) => {
                tracing::info!("Thumbnail generated for comic {} at {:?}", comic_id, path);
                Ok(Some(path.to_string_lossy().to_string()))
            }
            Err(e) => {
                tracing::warn!("Failed to generate thumbnail for comic {}: {}", comic_id, e);
                Ok(None)
            }
        }
    }

    /// Import a single page from source to cache and compute metadata
    fn import_single_page(
        source: &Path,
        cache_pages_dir: &Path,
        page_index: usize,
        filename: &str,
        extension: &str,
        relative_path: &str,
    ) -> Result<PageImportResult, String> {
        // Use zero-padded filenames (supports up to 9999 pages)
        let output_name = format!(
            "{:04}.{}",
            page_index + 1,
            if extension == "jpeg" {
                "jpg"
            } else {
                extension
            }
        );
        let output_path = cache_pages_dir.join(&output_name);

        std::fs::create_dir_all(cache_pages_dir)
            .map_err(|e| format!("Cannot create cache dir: {}", e))?;

        if let Err(e) = std::fs::copy(source, &output_path) {
            return Err(format!("Cannot copy file: {}", e));
        }

        match Self::process_page_file(&output_path) {
            Ok((w, h, hash)) => {
                let file_size = std::fs::metadata(&output_path).ok().map(|m| m.len() as i64);
                Ok(PageImportResult {
                    page_index: page_index as i32,
                    filename: filename.to_string(),
                    extension: extension.to_string(),
                    relative_path: relative_path.to_string(),
                    width: w as i64,
                    height: h as i64,
                    hash,
                    file_size,
                    cache_path: output_path,
                })
            }
            Err(e) => {
                let _ = std::fs::remove_file(&output_path);
                Err(format!("Corrupt image: {}", e))
            }
        }
    }

    /// Get comic by ID (used internally)
    async fn get_comic_by_id_inner(&self, id: i64) -> AppResult<ComicDTO> {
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
}

#[async_trait]
impl ImportEngineService for ImportEngineServiceImpl {
    async fn batch_import_folder(
        &self,
        app_handle: AppHandle,
        path: String,
        series_id: Option<i64>,
        cancel_flag: Arc<AtomicBool>,
    ) -> AppResult<Vec<ComicDTO>> {
        let start_time = Instant::now();
        let folder_path = PathBuf::from(&path);

        if !folder_path.exists() {
            return Err(AppError::FileNotFound(path));
        }

        let comic_title = folder_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        tracing::info!("Import started: folder={}", comic_title);

        self.emit_progress(
            &app_handle,
            &path,
            0,
            0,
            0,
            0,
            &comic_title,
            &ImportStatus::Scanning,
            start_time.elapsed().as_secs_f64(),
            None,
            None,
        );

        // Collect all image files
        let mut entries: Vec<_> = std::fs::read_dir(&folder_path)
            .map_err(|e| AppError::IoError(e.to_string()))?
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| Self::is_supported_image(&ext.to_lowercase()))
                    .unwrap_or(false)
            })
            .collect();

        entries.sort_by(|a, b| {
            file_service::compare_natural(
                &a.file_name().to_string_lossy(),
                &b.file_name().to_string_lossy(),
            )
        });

        let total_pages = entries.len() as u32;
        if total_pages == 0 {
            return Err(AppError::ValidationError(format!(
                "No supported images found in {} (supported: {:?})",
                path, SUPPORTED_EXTENSIONS
            )));
        }

        // Use folder path for dedup (not just first page hash)
        let canonical_path =
            std::fs::canonicalize(&folder_path).map_err(|e| AppError::IoError(e.to_string()))?;
        let file_path_str = canonical_path.to_string_lossy().to_string();

        let existing = sqlx::query_scalar::<_, i64>("SELECT id FROM comics WHERE file_path = ?")
            .bind(&file_path_str)
            .fetch_optional(&self.db)
            .await?;

        if let Some(existing_id) = existing {
            tracing::info!(
                "Folder already imported: {} (id={})",
                file_path_str,
                existing_id
            );
            let comic = self.get_comic_by_id_inner(existing_id).await?;
            return Ok(vec![comic]);
        }

        // Create comic record
        let mut tx = self.db.begin().await?;
        let comic_id: i64 = sqlx::query_scalar(
            r#"INSERT INTO comics (series_id, title, file_path, file_format, file_size, page_count, metadata_json, language)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?)
               RETURNING id"#,
        )
        .bind(series_id)
        .bind(&comic_title)
        .bind(&file_path_str)
        .bind("folder")
        .bind(None::<i64>)
        .bind(total_pages as i64)
        .bind(None::<String>)
        .bind(Some("ja".to_string()))
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;

        tracing::info!("Created comic record id={} for {}", comic_id, comic_title);

        // Create cache directories
        let comic_cache_dir = self.cache_dir.join(comic_id.to_string());
        let cache_pages_dir = comic_cache_dir.join("pages");
        std::fs::create_dir_all(&cache_pages_dir)?;

        let imported_count = Arc::new(AtomicU32::new(0));
        let skipped_count = Arc::new(AtomicU32::new(0));
        let corrupt_count = Arc::new(AtomicU32::new(0));

        // Prepare page entries for parallel processing
        let page_entries: Vec<_> = entries
            .iter()
            .enumerate()
            .map(|(idx, entry)| {
                let filename = entry.file_name().to_string_lossy().to_string();
                let ext = entry
                    .path()
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_default();
                let rel_path = filename.clone();
                (idx, entry.path().clone(), filename, ext, rel_path)
            })
            .collect();

        // Parallel processing with rayon
        let results: Vec<Result<PageImportResult, String>> = page_entries
            .par_iter()
            .map(|(idx, source_path, filename, ext, rel_path)| {
                if cancel_flag.load(Ordering::SeqCst) {
                    return Err("Cancelled".to_string());
                }
                Self::import_single_page(
                    source_path,
                    &cache_pages_dir,
                    *idx,
                    filename,
                    ext,
                    rel_path,
                )
            })
            .collect();

        // Collect results
        let mut page_records = Vec::new();
        let mut first_successful_page: Option<PathBuf> = None;

        for result in results {
            match result {
                Ok(imported) => {
                    imported_count.fetch_add(1, Ordering::SeqCst);
                    if first_successful_page.is_none() {
                        first_successful_page = Some(imported.cache_path.clone());
                    }
                    page_records.push((
                        imported.page_index,
                        imported.filename,
                        imported.extension,
                        imported.relative_path,
                        imported.width,
                        imported.height,
                        imported.file_size,
                        imported.hash,
                    ));
                }
                Err(e) => {
                    if e == "Cancelled" {
                        corrupt_count
                            .fetch_add(total_pages - page_records.len() as u32, Ordering::SeqCst);
                        break;
                    }
                    if e.starts_with("Corrupt") || e.contains("corrupt") || e.contains("Corrupt") {
                        corrupt_count.fetch_add(1, Ordering::SeqCst);
                        tracing::warn!("Corrupt image skipped: {}", e);
                    } else {
                        skipped_count.fetch_add(1, Ordering::SeqCst);
                        tracing::warn!("Skipped page: {}", e);
                    }
                }
            }

            let imported = imported_count.load(Ordering::SeqCst);
            if imported.is_multiple_of(10) || imported == total_pages {
                let current_file = if page_records.is_empty() {
                    ""
                } else {
                    &page_records[page_records.len() - 1].1
                };
                self.emit_progress(
                    &app_handle,
                    &path,
                    total_pages,
                    imported,
                    skipped_count.load(Ordering::SeqCst),
                    corrupt_count.load(Ordering::SeqCst),
                    current_file,
                    &ImportStatus::Processing,
                    start_time.elapsed().as_secs_f64(),
                    Some(comic_id),
                    None,
                );
            }
        }

        let imported = imported_count.load(Ordering::SeqCst);
        let skipped = skipped_count.load(Ordering::SeqCst);
        let corrupt = corrupt_count.load(Ordering::SeqCst);

        // Insert pages into database
        if !page_records.is_empty() {
            let mut tx = self.db.begin().await?;
            for (i, (_page_idx, filename, ext, rel_path, w, h, fsize, hash)) in
                page_records.iter().enumerate()
            {
                let page_number = (i + 1) as i64;
                sqlx::query(
                    r#"INSERT INTO pages (comic_id, page_number, filename, extension, relative_path, width, height, file_size, image_hash)
                       VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
                )
                .bind(comic_id)
                .bind(page_number)
                .bind(filename)
                .bind(ext)
                .bind(rel_path)
                .bind(w)
                .bind(h)
                .bind(fsize)
                .bind(hash)
                .execute(&mut *tx)
                .await?;
            }
            tx.commit().await?;
        }

        // Update comic page count
        sqlx::query("UPDATE comics SET page_count = ? WHERE id = ?")
            .bind(imported as i64)
            .bind(comic_id)
            .execute(&self.db)
            .await?;

        // Generate thumbnail
        if let Some(first_path) = first_successful_page {
            if let Some(thumb_path) =
                Self::generate_comic_thumbnail(comic_id, &self.cache_dir, &first_path)?
            {
                sqlx::query("UPDATE comics SET cover_thumb_path = ? WHERE id = ?")
                    .bind(&thumb_path)
                    .bind(comic_id)
                    .execute(&self.db)
                    .await?;
                tracing::info!("Thumbnail set for comic {} at {}", comic_id, thumb_path);
            }
        }

        // Record import history
        let elapsed = start_time.elapsed().as_secs_f64();
        let history_status = if cancel_flag.load(Ordering::SeqCst) {
            "cancelled"
        } else {
            "completed"
        };
        sqlx::query(
            r#"INSERT INTO import_history (source_path, comic_id, file_hash, file_format, total_pages, imported_pages, skipped_pages, corrupt_pages, status, started_at, finished_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now'), datetime('now'))"#,
        )
        .bind(&file_path_str)
        .bind(comic_id)
        .bind(None::<String>)
        .bind("folder")
        .bind(total_pages as i64)
        .bind(imported as i64)
        .bind(skipped as i64)
        .bind(corrupt as i64)
        .bind(history_status)
        .execute(&self.db)
        .await?;

        tracing::info!(
            "Import finished: {} pages in {:.1}s (imported={}, skipped={}, corrupt={})",
            total_pages,
            elapsed,
            imported,
            skipped,
            corrupt
        );

        self.emit_progress(
            &app_handle,
            &path,
            total_pages,
            imported,
            skipped,
            corrupt,
            &comic_title,
            &ImportStatus::Complete,
            elapsed,
            Some(comic_id),
            None,
        );

        let comic = self.get_comic_by_id_inner(comic_id).await?;
        Ok(vec![comic])
    }

    async fn batch_import_cbz(
        &self,
        app_handle: AppHandle,
        path: String,
        series_id: Option<i64>,
        cancel_flag: Arc<AtomicBool>,
    ) -> AppResult<Vec<ComicDTO>> {
        let start_time = Instant::now();
        let cbz_path = PathBuf::from(&path);

        if !cbz_path.exists() {
            return Err(AppError::FileNotFound(path));
        }

        let file_stem = cbz_path
            .file_stem()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        tracing::info!("Import started: cbz={}", file_stem);

        self.emit_progress(
            &app_handle,
            &path,
            0,
            0,
            0,
            0,
            &file_stem,
            &ImportStatus::Scanning,
            start_time.elapsed().as_secs_f64(),
            None,
            None,
        );

        // Check for duplicate by file_path
        let canonical_path =
            std::fs::canonicalize(&cbz_path).map_err(|e| AppError::IoError(e.to_string()))?;
        let file_path_str = canonical_path.to_string_lossy().to_string();

        let existing = sqlx::query_scalar::<_, i64>("SELECT id FROM comics WHERE file_path = ?")
            .bind(&file_path_str)
            .fetch_optional(&self.db)
            .await?;

        if let Some(existing_id) = existing {
            tracing::info!(
                "CBZ already imported: {} (id={})",
                file_path_str,
                existing_id
            );
            let comic = self.get_comic_by_id_inner(existing_id).await?;
            return Ok(vec![comic]);
        }

        // Compute file hash
        let file_size = std::fs::metadata(&cbz_path).ok().map(|m| m.len() as i64);
        let file_hash = thumbnail::compute_file_hash(&cbz_path).ok();

        // Check duplicate by file hash
        if let Some(ref hash) = file_hash {
            let dup =
                sqlx::query_scalar::<_, i64>("SELECT id FROM comics WHERE file_hash = ? LIMIT 1")
                    .bind(hash)
                    .fetch_optional(&self.db)
                    .await?;

            if let Some(dup_id) = dup {
                tracing::warn!("Duplicate CBZ by hash: id={}", dup_id);
                let comic = self.get_comic_by_id_inner(dup_id).await?;
                return Ok(vec![comic]);
            }
        }

        // Open ZIP archive synchronously for reading
        let zip_file =
            std::fs::File::open(&cbz_path).map_err(|e| AppError::IoError(e.to_string()))?;
        let mut archive =
            ZipArchive::new(zip_file).map_err(|e| AppError::ArchiveError(e.to_string()))?;

        // Collect image entries sorted naturally
        let mut image_entries: Vec<(usize, String)> = (0..archive.len())
            .filter_map(|i| archive.by_index(i).ok().map(|e| (i, e.name().to_string())))
            .filter(|(_, name)| {
                let ext = Path::new(name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_default();
                Self::is_supported_image(&ext)
            })
            .collect();

        image_entries.sort_by(|a, b| file_service::compare_natural(&a.1, &b.1));

        let total_pages = image_entries.len() as u32;
        if total_pages == 0 {
            return Err(AppError::ValidationError(format!(
                "No supported images found in CBZ: {}",
                path
            )));
        }

        // Create comic record
        let mut tx = self.db.begin().await?;
        // We need to release the archive before async work
        drop(archive);

        let comic_id: i64 = sqlx::query_scalar(
            r#"INSERT INTO comics (series_id, title, file_path, file_format, file_size, page_count, metadata_json, file_hash, language)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
               RETURNING id"#,
        )
        .bind(series_id)
        .bind(&file_stem)
        .bind(&file_path_str)
        .bind("cbz")
        .bind(file_size)
        .bind(total_pages as i64)
        .bind(None::<String>)
        .bind(&file_hash)
        .bind(Some("ja".to_string()))
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;

        let comic_cache_dir = self.cache_dir.join(comic_id.to_string());
        let cache_pages_dir = comic_cache_dir.join("pages");
        std::fs::create_dir_all(&cache_pages_dir)?;

        let imported_count = Arc::new(AtomicU32::new(0));
        let skipped_count = Arc::new(AtomicU32::new(0));
        let corrupt_count = Arc::new(AtomicU32::new(0));

        // Extract and process pages in parallel using rayon with synchronous ZIP
        // Each thread opens its own file handle to the archive
        let cbz_path_clone = cbz_path.clone();
        let results: Vec<Result<PageImportResult, String>> = image_entries
            .par_iter()
            .map(|(entry_index, entry_name)| {
                if cancel_flag.load(Ordering::SeqCst) {
                    return Err("Cancelled".to_string());
                }

                // Use zero-padded filenames (supports up to 9999 pages)
                let output_name = format!("{:04}.jpg", entry_index + 1);
                let output_path = cache_pages_dir.join(&output_name);

                // Open the archive and extract this specific entry synchronously
                let file_res = std::fs::File::open(&cbz_path_clone);
                let archive_res = file_res
                    .map_err(|e| format!("Failed to open CBZ: {}", e))
                    .and_then(|f| {
                        ZipArchive::new(f).map_err(|e| format!("Failed to read CBZ: {}", e))
                    });

                let mut archive = match archive_res {
                    Ok(a) => a,
                    Err(e) => return Err(e),
                };

                let mut entry = match archive.by_index(*entry_index) {
                    Ok(e) => e,
                    Err(e) => return Err(format!("Failed to read entry {}: {}", entry_name, e)),
                };

                // Create output file
                if let Some(parent) = output_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }

                let mut output_file = match std::fs::File::create(&output_path) {
                    Ok(f) => f,
                    Err(e) => return Err(format!("Failed to create output: {}", e)),
                };

                if let Err(e) = std::io::copy(&mut entry, &mut output_file) {
                    return Err(format!("Failed to extract {}: {}", entry_name, e));
                }

                // Get extension
                let ext = Path::new(entry_name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_default();

                // Process the extracted file
                match Self::process_page_file(&output_path) {
                    Ok((w, h, hash)) => {
                        let fsize = std::fs::metadata(&output_path).ok().map(|m| m.len() as i64);
                        Ok(PageImportResult {
                            page_index: *entry_index as i32,
                            filename: entry_name.to_string(),
                            extension: ext,
                            relative_path: entry_name.to_string(),
                            width: w as i64,
                            height: h as i64,
                            hash,
                            file_size: fsize,
                            cache_path: output_path.clone(),
                        })
                    }
                    Err(e) => {
                        let _ = std::fs::remove_file(&output_path);
                        Err(format!("Corrupt image: {}", e))
                    }
                }
            })
            .collect();

        // Collect results
        let mut page_records = Vec::new();
        let mut first_successful_page: Option<PathBuf> = None;

        for result in results {
            match result {
                Ok(imported) => {
                    imported_count.fetch_add(1, Ordering::SeqCst);
                    if first_successful_page.is_none() {
                        first_successful_page = Some(imported.cache_path.clone());
                    }
                    page_records.push((
                        imported.page_index,
                        imported.filename,
                        imported.extension,
                        imported.relative_path,
                        imported.width,
                        imported.height,
                        imported.file_size,
                        imported.hash,
                    ));
                }
                Err(e) => {
                    if e == "Cancelled" {
                        corrupt_count
                            .fetch_add(total_pages - page_records.len() as u32, Ordering::SeqCst);
                        break;
                    }
                    if e.starts_with("Corrupt") || e.contains("corrupt") || e.contains("Corrupt") {
                        corrupt_count.fetch_add(1, Ordering::SeqCst);
                        tracing::warn!("Corrupt image skipped in CBZ: {}", e);
                    } else {
                        skipped_count.fetch_add(1, Ordering::SeqCst);
                        tracing::warn!("Skipped page in CBZ: {}", e);
                    }
                }
            }

            let imported = imported_count.load(Ordering::SeqCst);
            if imported.is_multiple_of(10) || imported == total_pages {
                let current_file = if page_records.is_empty() {
                    ""
                } else {
                    &page_records[page_records.len() - 1].1
                };
                self.emit_progress(
                    &app_handle,
                    &path,
                    total_pages,
                    imported,
                    skipped_count.load(Ordering::SeqCst),
                    corrupt_count.load(Ordering::SeqCst),
                    current_file,
                    &ImportStatus::Processing,
                    start_time.elapsed().as_secs_f64(),
                    Some(comic_id),
                    None,
                );
            }
        }

        let imported = imported_count.load(Ordering::SeqCst);
        let skipped = skipped_count.load(Ordering::SeqCst);
        let corrupt = corrupt_count.load(Ordering::SeqCst);

        // Insert pages into database
        if !page_records.is_empty() {
            let mut tx = self.db.begin().await?;
            for (i, (_page_idx, filename, ext, rel_path, w, h, fsize, hash)) in
                page_records.iter().enumerate()
            {
                let page_number = (i + 1) as i64;
                sqlx::query(
                    r#"INSERT INTO pages (comic_id, page_number, filename, extension, relative_path, width, height, file_size, image_hash)
                       VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
                )
                .bind(comic_id)
                .bind(page_number)
                .bind(filename)
                .bind(ext)
                .bind(rel_path)
                .bind(w)
                .bind(h)
                .bind(fsize)
                .bind(hash)
                .execute(&mut *tx)
                .await?;
            }
            tx.commit().await?;
        }

        // Update page count
        sqlx::query("UPDATE comics SET page_count = ? WHERE id = ?")
            .bind(imported as i64)
            .bind(comic_id)
            .execute(&self.db)
            .await?;

        // Generate thumbnail
        if let Some(first_path) = first_successful_page {
            if let Some(thumb_path) =
                Self::generate_comic_thumbnail(comic_id, &self.cache_dir, &first_path)?
            {
                sqlx::query("UPDATE comics SET cover_thumb_path = ? WHERE id = ?")
                    .bind(&thumb_path)
                    .bind(comic_id)
                    .execute(&self.db)
                    .await?;
            }
        }

        // Record import history
        let elapsed = start_time.elapsed().as_secs_f64();
        let history_status = if cancel_flag.load(Ordering::SeqCst) {
            "cancelled"
        } else {
            "completed"
        };
        sqlx::query(
            r#"INSERT INTO import_history (source_path, comic_id, file_hash, file_format, total_pages, imported_pages, skipped_pages, corrupt_pages, status, started_at, finished_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, datetime('now'), datetime('now'))"#,
        )
        .bind(&file_path_str)
        .bind(comic_id)
        .bind(&file_hash)
        .bind("cbz")
        .bind(total_pages as i64)
        .bind(imported as i64)
        .bind(skipped as i64)
        .bind(corrupt as i64)
        .bind(history_status)
        .execute(&self.db)
        .await?;

        tracing::info!(
            "CBZ import finished: {} pages in {:.1}s (imported={}, skipped={}, corrupt={})",
            total_pages,
            elapsed,
            imported,
            skipped,
            corrupt
        );

        self.emit_progress(
            &app_handle,
            &path,
            total_pages,
            imported,
            skipped,
            corrupt,
            &file_stem,
            &ImportStatus::Complete,
            elapsed,
            Some(comic_id),
            file_hash,
        );

        let comic = self.get_comic_by_id_inner(comic_id).await?;
        Ok(vec![comic])
    }

    async fn get_import_history(&self, limit: i64) -> AppResult<Vec<ImportHistoryDTO>> {
        let history = sqlx::query_as::<_, ImportHistoryDTO>(
            r#"SELECT ih.id, ih.source_path, ih.comic_id, c.title as comic_title,
                      ih.file_hash, ih.file_format, ih.total_pages, ih.imported_pages,
                      ih.skipped_pages, ih.corrupt_pages, ih.file_size,
                      ih.status, ih.error_message, ih.started_at, ih.finished_at, ih.created_at
               FROM import_history ih
               LEFT JOIN comics c ON ih.comic_id = c.id
               ORDER BY ih.started_at DESC
               LIMIT ?"#,
        )
        .bind(limit)
        .fetch_all(&self.db)
        .await?;
        Ok(history)
    }

    fn cancel_import(&self) {
        // Cancel is handled via the cancel_flag parameter passed to batch methods
        tracing::info!("Import cancelled by user");
    }
}

// ─── Helper types ─────────────────────────────────────────────────────────

struct PageImportResult {
    page_index: i32,
    filename: String,
    extension: String,
    relative_path: String,
    width: i64,
    height: i64,
    hash: String,
    file_size: Option<i64>,
    cache_path: PathBuf,
}

// Manual FromRow for ImportHistoryDTO
impl sqlx::FromRow<'_, sqlx::sqlite::SqliteRow> for ImportHistoryDTO {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, sqlx::Error> {
        use sqlx::Row;
        Ok(Self {
            id: row.try_get("id")?,
            source_path: row.try_get("source_path")?,
            comic_id: row.try_get("comic_id")?,
            comic_title: row.try_get("comic_title")?,
            file_hash: row.try_get("file_hash")?,
            file_format: row.try_get("file_format")?,
            total_pages: row.try_get("total_pages")?,
            imported_pages: row.try_get("imported_pages")?,
            skipped_pages: row.try_get("skipped_pages")?,
            corrupt_pages: row.try_get("corrupt_pages")?,
            file_size: row.try_get("file_size")?,
            status: row.try_get("status")?,
            error_message: row.try_get("error_message")?,
            started_at: row.try_get("started_at")?,
            finished_at: row.try_get("finished_at")?,
            created_at: row.try_get("created_at")?,
        })
    }
}
