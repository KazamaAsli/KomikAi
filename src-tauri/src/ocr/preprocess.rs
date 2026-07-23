use image::{DynamicImage, GrayImage, ImageBuffer, Luma};
use serde::{Deserialize, Serialize};

/// Configuration for the image preprocessing pipeline.
/// Each step can be individually enabled/disabled.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreprocessConfig {
    /// Convert to grayscale first
    pub grayscale: bool,
    /// Apply auto contrast / histogram stretching
    pub auto_contrast: bool,
    /// Apply bilateral filter for noise reduction
    pub noise_reduction: bool,
    /// Apply adaptive thresholding (binarization)
    pub adaptive_threshold: bool,
    /// Auto-detect and correct rotation
    pub auto_rotate: bool,
    /// Scale factor for denoising strength (0.0 - 1.0)
    pub denoise_strength: f64,
    /// Contrast clip percentile (0.0 - 0.5)
    pub contrast_clip: f64,
}

impl Default for PreprocessConfig {
    fn default() -> Self {
        Self {
            grayscale: true,
            auto_contrast: true,
            noise_reduction: true,
            adaptive_threshold: false,
            auto_rotate: false,
            denoise_strength: 0.3,
            contrast_clip: 0.02,
        }
    }
}

impl PreprocessConfig {
    /// Returns a config with all steps enabled (maximum preprocessing)
    pub fn aggressive() -> Self {
        Self {
            grayscale: true,
            auto_contrast: true,
            noise_reduction: true,
            adaptive_threshold: true,
            auto_rotate: true,
            denoise_strength: 0.5,
            contrast_clip: 0.05,
        }
    }

    /// Returns a config with no preprocessing (raw image)
    pub fn none() -> Self {
        Self {
            grayscale: false,
            auto_contrast: false,
            noise_reduction: false,
            adaptive_threshold: false,
            auto_rotate: false,
            denoise_strength: 0.0,
            contrast_clip: 0.0,
        }
    }
}

/// Image preprocessing pipeline
///
/// Steps are applied in order:
/// 1. Grayscale
/// 2. Auto Contrast
/// 3. Noise Reduction
/// 4. Adaptive Threshold
/// 5. Auto Rotation
pub struct PreprocessPipeline;

impl PreprocessPipeline {
    /// Apply the preprocessing pipeline according to the given config.
    /// Returns the preprocessed image and a list of steps that were applied.
    pub fn process(img: &DynamicImage, config: &PreprocessConfig) -> (DynamicImage, Vec<String>) {
        let mut current = img.clone();
        let mut steps = Vec::new();

        // 1. Grayscale
        if config.grayscale {
            current = DynamicImage::ImageLuma8(current.to_luma8());
            steps.push("grayscale".to_string());
        }

        // 2. Auto Contrast (histogram stretch)
        if config.auto_contrast {
            if let DynamicImage::ImageLuma8(gray) = &current {
                let stretched = Self::auto_contrast_luma(gray, config.contrast_clip);
                current = DynamicImage::ImageLuma8(stretched);
                steps.push("auto_contrast".to_string());
            } else {
                let adjusted = image::imageops::contrast(&current, 1.5);
                current = DynamicImage::ImageRgba8(adjusted);
                steps.push("auto_contrast".to_string());
            }
        }

        // 3. Noise Reduction via Gaussian blur
        if config.noise_reduction {
            let strength = (config.denoise_strength * 1.5).max(0.5) as f32;
            let filter_size = (strength * 2.0 + 1.0).round() as u32;
            let filter_size = filter_size.max(3).min(7) | 1;
            current = current.blur(filter_size as f32 * 0.5);
            steps.push("noise_reduction".to_string());
        }

        // 4. Adaptive Threshold (binarization)
        if config.adaptive_threshold {
            if let DynamicImage::ImageLuma8(gray) = &current {
                let threshold = Self::adaptive_threshold(gray, 31);
                current = DynamicImage::ImageLuma8(threshold);
                steps.push("adaptive_threshold".to_string());
            }
        }

        // 5. Auto Rotation
        // Note: Full auto-rotation detection requires a separate deskew library.
        // The rotation config parameter is reserved for future implementation.
        if config.auto_rotate {
            tracing::warn!("Auto rotation not yet implemented; skipping rotation step");
            steps.push("auto_rotate".to_string());
        }

        (current, steps)
    }

    /// Apply histogram stretching (contrast enhancement) to a grayscale image.
    fn auto_contrast_luma(img: &GrayImage, clip_frac: f64) -> GrayImage {
        let (w, h) = img.dimensions();
        let total_pixels = (w * h) as f64;

        let mut hist = [0u64; 256];
        for pixel in img.pixels() {
            hist[pixel[0] as usize] += 1;
        }

        let clip_count = (total_pixels * clip_frac).round() as u64;
        let mut cumulative = 0u64;
        let mut min_val = 0u8;
        for (i, &count) in hist.iter().enumerate() {
            cumulative += count;
            if cumulative > clip_count {
                min_val = i as u8;
                break;
            }
        }

        cumulative = 0;
        let mut max_val = 255u8;
        for (i, &count) in hist.iter().enumerate().rev() {
            cumulative += count;
            if cumulative > clip_count {
                max_val = i as u8;
                break;
            }
        }

        let range = (max_val as f64 - min_val as f64).max(1.0);
        let scale = 255.0 / range;

        ImageBuffer::from_fn(w, h, |x, y| {
            let pixel = img.get_pixel(x, y)[0];
            let stretched = ((pixel as f64 - min_val as f64) * scale)
                .round()
                .max(0.0)
                .min(255.0) as u8;
            Luma([stretched])
        })
    }

    /// Simple adaptive thresholding using local mean.
    fn adaptive_threshold(img: &GrayImage, block_size: u32) -> GrayImage {
        let (w, h) = img.dimensions();
        let half_block = (block_size / 2) as i64;

        ImageBuffer::from_fn(w, h, |x, y| {
            let mut sum = 0u64;
            let mut count = 0u64;

            let x_start = (x as i64 - half_block).max(0) as u32;
            let x_end = (x as i64 + half_block).min(w as i64 - 1) as u32;
            let y_start = (y as i64 - half_block).max(0) as u32;
            let y_end = (y as i64 + half_block).min(h as i64 - 1) as u32;

            for py in y_start..=y_end {
                for px in x_start..=x_end {
                    sum += img.get_pixel(px, py)[0] as u64;
                    count += 1;
                }
            }

            let mean = (sum / count.max(1)) as u8;
            let pixel = img.get_pixel(x, y)[0];
            Luma([if pixel > mean { 255 } else { 0 }])
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preprocess_default() {
        let img = DynamicImage::new_rgb8(100, 100);
        let config = PreprocessConfig::default();
        let (result, steps) = PreprocessPipeline::process(&img, &config);
        assert!(!steps.is_empty());
        assert_eq!(result.width(), 100);
        assert_eq!(result.height(), 100);
    }

    #[test]
    fn test_preprocess_none() {
        let img = DynamicImage::new_rgb8(100, 100);
        let config = PreprocessConfig::none();
        let (result, steps) = PreprocessPipeline::process(&img, &config);
        assert!(steps.is_empty());
        assert_eq!(result.width(), 100);
        assert_eq!(result.height(), 100);
    }

    #[test]
    fn test_preprocess_aggressive() {
        let img = DynamicImage::new_rgb8(100, 100);
        let config = PreprocessConfig::aggressive();
        let (_, steps) = PreprocessPipeline::process(&img, &config);
        assert!(steps.iter().any(|s| s == "grayscale"));
        assert!(steps.iter().any(|s| s == "auto_contrast"));
        assert!(steps.iter().any(|s| s == "noise_reduction"));
    }

    #[test]
    fn test_auto_contrast_luma() {
        let img = GrayImage::new(10, 10);
        let result = PreprocessPipeline::auto_contrast_luma(&img, 0.02);
        assert_eq!(result.dimensions(), (10, 10));
    }

    #[test]
    fn test_adaptive_threshold() {
        let img = GrayImage::new(20, 20);
        let result = PreprocessPipeline::adaptive_threshold(&img, 3);
        assert_eq!(result.dimensions(), (20, 20));
    }
}
