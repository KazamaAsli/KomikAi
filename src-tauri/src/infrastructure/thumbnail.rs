use std::path::{Path, PathBuf};

use image::GenericImageView;

use crate::error::AppResult;

/// Maximum thumbnail width in pixels
const THUMB_WIDTH: u32 = 300;
/// JPEG quality for thumbnails (1-100)
const JPEG_QUALITY: u8 = 80;

/// Generate a thumbnail from a source image path
pub fn generate_thumbnail(source_path: &Path, output_path: &Path) -> AppResult<PathBuf> {
    // Ensure output directory exists
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Load image
    let img = image::open(source_path).map_err(|e| {
        crate::error::AppError::InternalError(format!("Failed to open image: {}", e))
    })?;

    // Calculate new dimensions maintaining aspect ratio
    let (orig_w, orig_h) = img.dimensions();
    let (new_w, new_h) = if orig_w > THUMB_WIDTH {
        let ratio = THUMB_WIDTH as f64 / orig_w as f64;
        let h = (orig_h as f64 * ratio).round() as u32;
        (THUMB_WIDTH, h.max(1))
    } else {
        (orig_w, orig_h)
    };

    // Resize
    let thumbnail = img.resize_exact(new_w, new_h, image::imageops::FilterType::Lanczos3);

    // Save as JPEG
    thumbnail.save(output_path).map_err(|e| {
        crate::error::AppError::InternalError(format!("Failed to save thumbnail: {}", e))
    })?;

    Ok(output_path.to_path_buf())
}

/// Compute blake3 hash of a file
pub fn compute_file_hash(path: &Path) -> AppResult<String> {
    use std::io::Read;

    let mut file = std::fs::File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0u8; 65536]; // 64KB buffer

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(hasher.finalize().to_hex().to_string())
}

/// Compute blake3 hash of raw data
pub fn compute_hash_from_data(data: &[u8]) -> String {
    blake3::hash(data).to_hex().to_string()
}
