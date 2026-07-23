use crate::error::AppResult;
use crate::infrastructure::archive_reader::get_reader;
use std::path::{Path, PathBuf};

/// Information about a single page in an archive
pub struct PageInfo {
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub file_size: Option<i64>,
    pub entry_name: String,
}

/// File system abstraction service
pub struct FileService;

impl Default for FileService {
    fn default() -> Self {
        Self::new()
    }
}

impl FileService {
    pub fn new() -> Self {
        Self
    }

    /// Scan pages in a comic file/folder without extracting images
    pub async fn scan_pages(&self, path: &Path, format: &str) -> AppResult<Vec<PageInfo>> {
        match format {
            "folder" => self.scan_folder(path).await,
            _ => self.scan_archive(path, format).await,
        }
    }

    async fn scan_folder(&self, path: &Path) -> AppResult<Vec<PageInfo>> {
        let mut entries = Vec::new();

        let mut dir_entries: Vec<_> = std::fs::read_dir(path)?
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| {
                        matches!(
                            ext.to_lowercase().as_str(),
                            "jpg" | "jpeg" | "png" | "webp" | "avif" | "bmp"
                        )
                    })
                    .unwrap_or(false)
            })
            .collect();

        // Sort by filename for consistent ordering
        dir_entries.sort_by(|a, b| {
            natural_sort::natural_cmp(
                &a.file_name().to_string_lossy(),
                &b.file_name().to_string_lossy(),
            )
        });

        for entry in dir_entries {
            let meta = entry.metadata().ok();
            entries.push(PageInfo {
                width: None, // Would need image crate to read dimensions
                height: None,
                file_size: meta.map(|m| m.len() as i64),
                entry_name: entry.file_name().to_string_lossy().to_string(),
            });
        }

        Ok(entries)
    }

    async fn scan_archive(&self, path: &Path, format: &str) -> AppResult<Vec<PageInfo>> {
        let reader = get_reader(format)?;
        let entries = reader.list_files(path).await?;

        // Filter image files and sort
        let mut image_entries: Vec<_> = entries
            .into_iter()
            .filter(|e| {
                let ext = Path::new(&e.name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_default();
                matches!(
                    ext.as_str(),
                    "jpg" | "jpeg" | "png" | "webp" | "avif" | "bmp" | "gif"
                )
            })
            .collect();

        image_entries.sort_by(|a, b| natural_sort::natural_cmp(&a.name, &b.name));

        Ok(image_entries
            .into_iter()
            .map(|e| PageInfo {
                width: None,
                height: None,
                file_size: Some(e.size as i64),
                entry_name: e.name,
            })
            .collect())
    }
}

/// Extract a specific page from a comic archive to a cache file
pub async fn extract_page_from_archive(
    archive_path: &Path,
    format: &str,
    page_number: u32,
    output_path: &Path,
) -> AppResult<PathBuf> {
    // Ensure output directory exists
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let reader = get_reader(format)?;
    reader
        .extract_page(archive_path, page_number, output_path)
        .await?;

    Ok(output_path.to_path_buf())
}

/// Get the file extension from a path, handling comic formats
pub fn get_comic_format(path: &Path) -> Option<String> {
    if path.is_dir() {
        return Some("folder".to_string());
    }

    let ext = path.extension()?.to_str()?.to_lowercase();
    match ext.as_str() {
        "cbz" | "zip" => Some("cbz".to_string()),
        "cbr" | "rar" => Some("cbr".to_string()),
        "pdf" => Some("pdf".to_string()),
        _ => None,
    }
}

/// Natural sort for filenames (001.jpg < 010.jpg < 100.jpg)
///
/// Compare two strings using natural sort order (numbers sorted numerically)
pub fn compare_natural(a: &str, b: &str) -> std::cmp::Ordering {
    natural_sort::natural_cmp(a, b)
}

mod natural_sort {
    use std::cmp::Ordering;

    pub fn natural_cmp(a: &str, b: &str) -> Ordering {
        let mut a_chars = a.chars().peekable();
        let mut b_chars = b.chars().peekable();

        loop {
            match (a_chars.next(), b_chars.next()) {
                (None, None) => return Ordering::Equal,
                (None, _) => return Ordering::Less,
                (_, None) => return Ordering::Greater,
                (Some(ac), Some(bc)) => {
                    if ac.is_ascii_digit() && bc.is_ascii_digit() {
                        // Compare numbers as integers
                        let mut a_num = String::new();
                        a_num.push(ac);
                        while let Some(&c) = a_chars.peek() {
                            if c.is_ascii_digit() {
                                a_num.push(c);
                                a_chars.next();
                            } else {
                                break;
                            }
                        }

                        let mut b_num = String::new();
                        b_num.push(bc);
                        while let Some(&c) = b_chars.peek() {
                            if c.is_ascii_digit() {
                                b_num.push(c);
                                b_chars.next();
                            } else {
                                break;
                            }
                        }

                        match a_num.len().cmp(&b_num.len()) {
                            Ordering::Equal => match a_num.cmp(&b_num) {
                                Ordering::Equal => continue,
                                ord => return ord,
                            },
                            ord => return ord,
                        }
                    } else if ac != bc {
                        return ac.cmp(&bc);
                    }
                }
            }
        }
    }
}
