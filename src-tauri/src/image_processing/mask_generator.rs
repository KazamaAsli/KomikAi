use image::{GrayImage, Luma, RgbaImage};

use crate::overlay::OverlayRegion;

/// Generate binary masks from bubble regions for inpainting
pub struct MaskGenerator;

impl MaskGenerator {
    /// Generate a mask image from overlay regions (bubbles/OCR)
    /// Returns a grayscale mask where white = area to inpaint
    pub fn generate_mask(
        regions: &[OverlayRegion],
        image_width: u32,
        image_height: u32,
        padding: u32,
    ) -> GrayImage {
        let mut mask = GrayImage::new(image_width, image_height);

        for region in regions {
            if region.original_text.is_empty() && region.translated_text.is_empty() {
                continue;
            }

            let x = (region.bbox_x * image_width as f64) as i64;
            let y = (region.bbox_y * image_height as f64) as i64;
            let w = (region.bbox_width * image_width as f64) as i64;
            let h = (region.bbox_height * image_height as f64) as i64;
            let pad = padding as i64;

            let x0 = (x - pad).clamp(0, image_width as i64 - 1) as u32;
            let y0 = (y - pad).clamp(0, image_height as i64 - 1) as u32;
            let x1 = (x + w + pad).clamp(0, image_width as i64) as u32;
            let y1 = (y + h + pad).clamp(0, image_height as i64) as u32;

            for my in y0..y1 {
                for mx in x0..x1 {
                    mask.put_pixel(mx, my, Luma([255]));
                }
            }
        }
        mask
    }

    /// Generate a mask preserving bubble outlines
    pub fn generate_mask_preserve_outlines(
        regions: &[OverlayRegion],
        image_width: u32,
        image_height: u32,
        _padding: u32,
        outline_width: u32,
    ) -> GrayImage {
        let mut mask = GrayImage::new(image_width, image_height);

        for region in regions {
            if region.original_text.is_empty() && region.translated_text.is_empty() {
                continue;
            }

            let x = (region.bbox_x * image_width as f64) as i64;
            let y = (region.bbox_y * image_height as f64) as i64;
            let w = (region.bbox_width * image_width as f64) as i64;
            let h = (region.bbox_height * image_width as f64) as i64;

            let x0 = (x + outline_width as i64).clamp(0, image_width as i64 - 1) as u32;
            let y0 = (y + outline_width as i64).clamp(0, image_height as i64 - 1) as u32;
            let x1 = (x + w - outline_width as i64).clamp(0, image_width as i64) as u32;
            let y1 = (y + h - outline_width as i64).clamp(0, image_height as i64) as u32;

            for my in y0..y1 {
                for mx in x0..x1 {
                    mask.put_pixel(mx, my, Luma([255]));
                }
            }
        }
        mask
    }

    /// Apply a feathered (soft) edge to the mask using blur (sigma as f32)
    pub fn feather_mask(mask: &GrayImage, radius: u32) -> GrayImage {
        let blurred = image::imageops::blur(mask, radius.max(1) as f32);
        let mut feathered = GrayImage::new(mask.width(), mask.height());
        for y in 0..mask.height() {
            for x in 0..mask.width() {
                let val = blurred.get_pixel(x, y)[0];
                let smooth_val = if val > 20 { val.min(255) } else { 0 };
                feathered.put_pixel(x, y, Luma([smooth_val]));
            }
        }
        feathered
    }

    /// Convert grayscale mask to RGBA mask image for debug visualization
    pub fn mask_to_rgba(mask: &GrayImage) -> RgbaImage {
        let (w, h) = mask.dimensions();
        let mut rgba = RgbaImage::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let v = mask.get_pixel(x, y)[0];
                rgba.put_pixel(x, y, image::Rgba([255, 0, 0, v]));
            }
        }
        rgba
    }

    /// Compute mask coverage percentage
    pub fn mask_coverage(mask: &GrayImage) -> f64 {
        let total = mask.width() as u64 * mask.height() as u64;
        if total == 0 {
            return 0.0;
        }
        let masked: u64 = mask.pixels().filter(|p| p[0] > 0).count() as u64;
        (masked as f64 / total as f64) * 100.0
    }
}
