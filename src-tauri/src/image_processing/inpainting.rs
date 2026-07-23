use image::Pixel;
use image::{DynamicImage, GrayImage, RgbaImage};

use crate::image_processing::config::InpaintingBackend;

/// Inpainting engine supporting multiple backends
pub struct InpaintingEngine;

impl InpaintingEngine {
    /// Main inpainting entry point - dispatches to the appropriate backend
    pub fn inpaint(
        image: &DynamicImage,
        mask: &GrayImage,
        backend: InpaintingBackend,
    ) -> DynamicImage {
        match backend {
            InpaintingBackend::FastInterpolation => Self::fast_interpolation(image, mask),
            InpaintingBackend::PatchMatch => Self::patch_match_basic(image, mask),
            InpaintingBackend::EdgeAware => Self::edge_aware_inpaint(image, mask),
        }
    }

    /// Fast interpolation-based inpainting (Telea-style simplified)
    /// Fills masked pixels by interpolating from nearest known pixels
    fn fast_interpolation(image: &DynamicImage, mask: &GrayImage) -> DynamicImage {
        let mut result = image.to_rgba8();
        let (width, height) = result.dimensions();

        // Build a list of masked pixels sorted by distance from nearest known pixel
        let mut masked_pixels: Vec<(u32, u32, u32)> = Vec::new(); // (x, y, distance)

        for y in 0..height {
            for x in 0..width {
                if mask.get_pixel(x, y)[0] > 128 {
                    let dist = Self::nearest_known_distance(x, y, mask, 20);
                    masked_pixels.push((x, y, dist));
                }
            }
        }

        // Sort by distance (closest first) for progressive filling
        masked_pixels.sort_by_key(|(_, _, d)| *d);

        // Fill each masked pixel by sampling neighboring known pixels
        for &(mx, my, _) in &masked_pixels {
            let color = Self::sample_neighborhood(&result, mask, mx, my, 5);
            result.put_pixel(mx, my, color);
        }

        DynamicImage::ImageRgba8(result)
    }

    /// Find distance from (x,y) to the nearest non-masked pixel
    fn nearest_known_distance(x: u32, y: u32, mask: &GrayImage, max_dist: u32) -> u32 {
        let (w, h) = mask.dimensions();
        let mut min_dist = max_dist;

        for dy in 0..=max_dist {
            for dx in 0..=max_dist {
                if dx * dx + dy * dy >= min_dist * min_dist {
                    continue;
                }
                // Check all 4 quadrants
                for &(sx, sy) in &[
                    (x as i64 + dx as i64, y as i64 + dy as i64),
                    (x as i64 + dx as i64, y as i64 - dy as i64),
                    (x as i64 - dx as i64, y as i64 + dy as i64),
                    (x as i64 - dx as i64, y as i64 - dy as i64),
                ] {
                    if sx >= 0
                        && sx < w as i64
                        && sy >= 0
                        && sy < h as i64
                        && mask.get_pixel(sx as u32, sy as u32)[0] < 128
                    {
                        let dist = dx * dx + dy * dy;
                        if dist < min_dist {
                            min_dist = dist;
                        }
                    }
                }
            }
        }

        min_dist
    }

    /// Sample color from neighboring known pixels using weighted average
    fn sample_neighborhood(
        img: &RgbaImage,
        mask: &GrayImage,
        x: u32,
        y: u32,
        radius: u32,
    ) -> image::Rgba<u8> {
        let (w, h) = img.dimensions();
        let mut total_weight = 0.0f64;
        let mut r_sum = 0.0f64;
        let mut g_sum = 0.0f64;
        let mut b_sum = 0.0f64;
        let mut a_sum = 0.0f64;

        for dy in 0..=radius {
            for dx in 0..=radius {
                let weight = 1.0 / ((dx * dx + dy * dy) as f64 + 1.0);
                for &(sx, sy) in &[
                    (x as i64 + dx as i64, y as i64 + dy as i64),
                    (x as i64 + dx as i64, y as i64 - dy as i64),
                    (x as i64 - dx as i64, y as i64 + dy as i64),
                    (x as i64 - dx as i64, y as i64 - dy as i64),
                ] {
                    if sx >= 0 && sx < w as i64 && sy >= 0 && sy < h as i64 {
                        let ux = sx as u32;
                        let uy = sy as u32;
                        if mask.get_pixel(ux, uy)[0] < 128 {
                            let p = img.get_pixel(ux, uy).channels();
                            r_sum += p[0] as f64 * weight;
                            g_sum += p[1] as f64 * weight;
                            b_sum += p[2] as f64 * weight;
                            a_sum += p[3] as f64 * weight;
                            total_weight += weight;
                        }
                    }
                }
            }
        }

        if total_weight > 0.0 {
            image::Rgba([
                (r_sum / total_weight).round() as u8,
                (g_sum / total_weight).round() as u8,
                (b_sum / total_weight).round() as u8,
                (a_sum / total_weight).round() as u8,
            ])
        } else if radius < 20 {
            // Fallback: expand search radius
            Self::sample_neighborhood(img, mask, x, y, radius + 5)
        } else {
            // Use average of the entire image as last resort
            image::Rgba([128, 128, 128, 255])
        }
    }

    /// Basic patch-match style inpainting (simplified)
    /// Uses larger patches for better texture preservation
    fn patch_match_basic(image: &DynamicImage, mask: &GrayImage) -> DynamicImage {
        // Start with fast interpolation, then refine with patch matching
        let mut result = Self::fast_interpolation(image, mask).to_rgba8();
        let (width, height) = result.dimensions();

        // Collect masked regions
        let mut masked: Vec<(u32, u32)> = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if mask.get_pixel(x, y)[0] > 128 {
                    masked.push((x, y));
                }
            }
        }

        // Simple patch refinement: for each masked pixel, find similar patch
        // in known region and blend
        if masked.len() < 10000 {
            // Only for small masks
            let patch_size = 3;
            for &(mx, my) in &masked {
                let patch = Self::extract_patch(&result, mx, my, patch_size);
                let best_match =
                    Self::find_best_patch(&result, mask, &patch, mx, my, patch_size, width, height);
                if let Some((bx, by)) = best_match {
                    let source_pixel = result.get_pixel(bx, by);
                    let current = result.get_pixel(mx, my);
                    // Blend: 70% source, 30% current
                    let blended = image::Rgba([
                        (source_pixel[0] as u16 * 7 / 10 + current[0] as u16 * 3 / 10) as u8,
                        (source_pixel[1] as u16 * 7 / 10 + current[1] as u16 * 3 / 10) as u8,
                        (source_pixel[2] as u16 * 7 / 10 + current[2] as u16 * 3 / 10) as u8,
                        current[3],
                    ]);
                    result.put_pixel(mx, my, blended);
                }
            }
        }

        DynamicImage::ImageRgba8(result)
    }

    fn extract_patch(img: &RgbaImage, cx: u32, cy: u32, radius: u32) -> Vec<[u8; 4]> {
        let (w, h) = img.dimensions();
        let mut patch = Vec::new();
        for dy in 0..=radius * 2 {
            for dx in 0..=radius * 2 {
                let px = (cx as i64 + dx as i64 - radius as i64).clamp(0, w as i64 - 1) as u32;
                let py = (cy as i64 + dy as i64 - radius as i64).clamp(0, h as i64 - 1) as u32;
                let p = img.get_pixel(px, py).channels();
                patch.push([p[0], p[1], p[2], p[3]]);
            }
        }
        patch
    }

    fn find_best_patch(
        img: &RgbaImage,
        mask: &GrayImage,
        target_patch: &[[u8; 4]],
        _cx: u32,
        _cy: u32,
        radius: u32,
        width: u32,
        height: u32,
    ) -> Option<(u32, u32)> {
        let mut best_dist = f64::MAX;
        let mut best_pos = None;
        let search_radius = 30u32;

        for sy in (radius..height).step_by(2) {
            for sx in (radius..width).step_by(2) {
                // Only search in unmasked area
                if mask.get_pixel(sx, sy)[0] > 128 {
                    continue;
                }

                // Quick distance check - skip if too far
                if sx.abs_diff(_cx) > search_radius || sy.abs_diff(_cy) > search_radius {
                    continue;
                }

                let source_patch = Self::extract_patch(img, sx, sy, radius);
                let dist: f64 = target_patch
                    .iter()
                    .zip(source_patch.iter())
                    .map(|(a, b)| {
                        let dr = a[0] as f64 - b[0] as f64;
                        let dg = a[1] as f64 - b[1] as f64;
                        let db = a[2] as f64 - b[2] as f64;
                        dr * dr + dg * dg + db * db
                    })
                    .sum();

                if dist < best_dist {
                    best_dist = dist;
                    best_pos = Some((sx, sy));
                }
            }
        }

        best_pos
    }

    /// Edge-aware inpainting that preserves strong edges
    fn edge_aware_inpaint(image: &DynamicImage, mask: &GrayImage) -> DynamicImage {
        // Detect edges in the image using Sobel-like simple gradient
        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();

        // Compute simple gradient magnitude
        let mut edges = GrayImage::new(width, height);
        for y in 1..height - 1 {
            for x in 1..width - 1 {
                let gx = rgba.get_pixel(x + 1, y)[0] as i32 - rgba.get_pixel(x - 1, y)[0] as i32;
                let gy = rgba.get_pixel(x, y + 1)[0] as i32 - rgba.get_pixel(x, y - 1)[0] as i32;
                let mag = ((gx * gx + gy * gy) as f64).sqrt().min(255.0) as u8;
                edges.put_pixel(x, y, image::Luma([mag]));
            }
        }

        // Combine fast interpolation with edge awareness
        let mut result = Self::fast_interpolation(image, mask).to_rgba8();

        // For masked areas near strong edges, blend more carefully
        for y in 0..height {
            for x in 0..width {
                if mask.get_pixel(x, y)[0] > 128 {
                    let edge_strength = edges.get_pixel(x, y)[0] as f64 / 255.0;
                    if edge_strength > 0.3 {
                        // Near edge: use directional interpolation
                        let color = Self::directional_sample(&rgba, mask, &edges, x, y, 3);
                        result.put_pixel(x, y, color);
                    }
                }
            }
        }

        DynamicImage::ImageRgba8(result)
    }

    /// Sample along the edge direction for better edge preservation
    fn directional_sample(
        img: &RgbaImage,
        mask: &GrayImage,
        _edges: &GrayImage,
        x: u32,
        y: u32,
        radius: u32,
    ) -> image::Rgba<u8> {
        let (w, h) = img.dimensions();
        let mut r_sum = 0.0f64;
        let mut g_sum = 0.0f64;
        let mut b_sum = 0.0f64;
        let mut total = 0.0f64;

        // Sample along horizontal and vertical directions separately
        for &(dx, dy, weight) in &[
            (1i32, 0i32, 2.0),
            (-1, 0, 2.0),
            (0, 1, 1.0),
            (0, -1, 1.0),
            (1, 1, 0.5),
            (-1, -1, 0.5),
            (1, -1, 0.5),
            (-1, 1, 0.5),
        ] {
            for d in 1..=radius {
                let nx = x as i32 + dx * d as i32;
                let ny = y as i32 + dy * d as i32;
                if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                    let ux = nx as u32;
                    let uy = ny as u32;
                    if mask.get_pixel(ux, uy)[0] < 128 {
                        let p = img.get_pixel(ux, uy).channels();
                        let w = weight / (d as f64);
                        r_sum += p[0] as f64 * w;
                        g_sum += p[1] as f64 * w;
                        b_sum += p[2] as f64 * w;
                        total += w;
                        break; // Take first known pixel in each direction
                    }
                }
            }
        }

        if total > 0.0 {
            image::Rgba([
                (r_sum / total).round() as u8,
                (g_sum / total).round() as u8,
                (b_sum / total).round() as u8,
                255,
            ])
        } else {
            *img.get_pixel(x, y)
        }
    }
}
