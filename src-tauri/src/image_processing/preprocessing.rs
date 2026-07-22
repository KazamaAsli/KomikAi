use image::DynamicImage;

/// Image preprocessing utilities for the inpainting pipeline
pub struct Preprocessor;

impl Preprocessor {
    /// Prepare image for processing: normalize, optionally downscale
    pub fn prepare(img: &DynamicImage, max_dimension: u32) -> (DynamicImage, f64) {
        let (w, h) = (img.width(), img.height());
        let max_dim = w.max(h) as f64;
        let scale = if max_dim > max_dimension as f64 {
            max_dimension as f64 / max_dim
        } else {
            1.0
        };

        let processed = if scale < 1.0 {
            let new_w = (w as f64 * scale).round() as u32;
            let new_h = (h as f64 * scale).round() as u32;
            img.resize_exact(new_w, new_h, image::imageops::FilterType::Lanczos3)
        } else {
            img.clone()
        };

        (processed, scale)
    }

    /// Convert image to RGBA8 for pixel-level manipulation
    pub fn to_rgba8(img: &DynamicImage) -> image::RgbaImage {
        img.to_rgba8()
    }

    /// Apply Gaussian blur for noise reduction (sigma in pixels)
    pub fn reduce_noise(img: &DynamicImage, sigma: f32) -> DynamicImage {
        if sigma > 0.0 {
            let blurred = image::imageops::blur(img, sigma);
            DynamicImage::ImageRgba8(blurred)
        } else {
            img.clone()
        }
    }

    /// Apply anti-aliasing via light blur
    pub fn apply_anti_alias(img: &DynamicImage) -> DynamicImage {
        let blurred = image::imageops::blur(img, 1.0);
        DynamicImage::ImageRgba8(blurred)
    }
}
