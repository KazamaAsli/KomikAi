use std::path::Path;

use async_trait::async_trait;

use crate::error::AppResult;

/// Represents a file entry inside an archive
#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub name: String,
    pub size: u64,
    pub is_directory: bool,
}

/// Trait for reading different archive formats
#[async_trait]
pub trait ArchiveReader: Send + Sync {
    /// List all files in the archive
    async fn list_files(&self, path: &Path) -> AppResult<Vec<ArchiveEntry>>;

    /// Extract a specific page by number (1-based) to output path
    async fn extract_page(
        &self,
        archive_path: &Path,
        page_number: u32,
        output_path: &Path,
    ) -> AppResult<()>;
}

/// Get the appropriate reader for a given format
pub fn get_reader(format: &str) -> AppResult<Box<dyn ArchiveReader>> {
    match format {
        "cbz" | "zip" => Ok(Box::new(ZipReader)),
        "folder" => Ok(Box::new(FolderReader)),
        _ => Err(crate::error::AppError::UnsupportedFormat(
            format.to_string(),
        )),
    }
}

// ─── ZIP Reader ───────────────────────────────────────────────────────────

pub struct ZipReader;

#[async_trait]
impl ArchiveReader for ZipReader {
    async fn list_files(&self, path: &Path) -> AppResult<Vec<ArchiveEntry>> {
        let file = std::fs::File::open(path)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| crate::error::AppError::ArchiveError(e.to_string()))?;

        let mut entries = Vec::with_capacity(archive.len());

        for i in 0..archive.len() {
            let entry = archive
                .by_index(i)
                .map_err(|e| crate::error::AppError::ArchiveError(e.to_string()))?;

            entries.push(ArchiveEntry {
                name: entry.name().to_string(),
                size: entry.size(),
                is_directory: entry.is_dir(),
            });
        }

        Ok(entries)
    }

    async fn extract_page(
        &self,
        archive_path: &Path,
        page_number: u32,
        output_path: &Path,
    ) -> AppResult<()> {
        let file = std::fs::File::open(archive_path)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| crate::error::AppError::ArchiveError(e.to_string()))?;

        // List and sort entries first
        let mut entries: Vec<(usize, String)> = (0..archive.len())
            .filter_map(|i| archive.by_index(i).ok().map(|e| (i, e.name().to_string())))
            .filter(|(_, name)| {
                let ext = std::path::Path::new(name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_default();
                matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp")
            })
            .collect();

        // Natural sort: compare numeric prefixes first, then alphabetically
        entries.sort_by(|a, b| {
            let a_name = &a.1;
            let b_name = &b.1;
            crate::infrastructure::file_service::compare_natural(a_name, b_name)
        });
        let idx = (page_number as usize).saturating_sub(1); // Page number is 1-based, array is 0-based
        if idx >= entries.len() {
            return Err(crate::error::AppError::PageNotFound {
                comic_id: 0,
                page_number,
            });
        }

        let (entry_index, _) = &entries[idx];
        let mut entry = archive
            .by_index(*entry_index)
            .map_err(|e| crate::error::AppError::ArchiveError(e.to_string()))?;

        let mut output_file = std::fs::File::create(output_path)?;
        std::io::copy(&mut entry, &mut output_file)?;

        Ok(())
    }
}

// ─── Folder Reader ────────────────────────────────────────────────────────

pub struct FolderReader;

#[async_trait]
impl ArchiveReader for FolderReader {
    async fn list_files(&self, path: &Path) -> AppResult<Vec<ArchiveEntry>> {
        let mut entries = Vec::new();

        let mut dir_entries: Vec<_> = std::fs::read_dir(path)?.filter_map(|e| e.ok()).collect();

        dir_entries.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

        for entry in dir_entries {
            let meta = entry.metadata()?;
            entries.push(ArchiveEntry {
                name: entry.file_name().to_string_lossy().to_string(),
                size: meta.len(),
                is_directory: meta.is_dir(),
            });
        }

        Ok(entries)
    }

    async fn extract_page(
        &self,
        archive_path: &Path,
        page_number: u32,
        output_path: &Path,
    ) -> AppResult<()> {
        let entries = self.list_files(archive_path).await?;

        // Filter image files
        let image_entries: Vec<_> = entries
            .into_iter()
            .filter(|e| !e.is_directory)
            .filter(|e| {
                let ext = std::path::Path::new(&e.name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_default();
                matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp")
            })
            .collect();

        let idx = (page_number as usize).saturating_sub(1); // Page number is 1-based, array is 0-based
        if idx >= image_entries.len() {
            return Err(crate::error::AppError::PageNotFound {
                comic_id: 0,
                page_number,
            });
        }

        let source_path = archive_path.join(&image_entries[idx].name);
        std::fs::copy(&source_path, output_path)?;

        Ok(())
    }
}
