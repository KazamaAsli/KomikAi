use image::{DynamicImage, GrayImage};
use serde::{Deserialize, Serialize};

use crate::error::AppResult;

/// A detected bubble candidate from image analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BubbleCandidate {
    /// Unique index for this bubble on the page
    pub bubble_index: u32,
    /// Detected bubble type
    pub bubble_type: BubbleType,
    /// Bounding box [x, y, width, height] as fraction of page dimensions (0.0–1.0)
    pub bbox: [f64; 4],
    /// Center point [cx, cy] as fraction
    pub center: [f64; 2],
    /// Area as fraction of total page area
    pub area_fraction: f64,
    /// Polygon contour points (for debug overlay) — each point is [x, y] as fraction
    pub contour: Vec<[f64; 2]>,
    /// Detection confidence 0.0–1.0
    pub confidence: f64,
    /// Aspect ratio (width/height)
    pub aspect_ratio: f64,
    /// Roundness metric: 1.0 = perfect circle, < 0.5 = elongated
    pub roundness: f64,
}

/// Types of comic bubbles
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum BubbleType {
    Speech,
    Thought,
    Caption,
    Narration,
    Unknown,
}

/// Detection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionConfig {
    /// Minimum bubble area as fraction of page
    pub min_area_fraction: f64,
    /// Maximum bubble area as fraction of page
    pub max_area_fraction: f64,
    /// Minimum roundness (0.0–1.0) to consider a region as bubble
    pub min_roundness: f64,
    /// Threshold value for binarization (0–255)
    pub binary_threshold: u8,
    /// Whether to invert (for manga with dark backgrounds)
    pub invert: bool,
    /// Minimum contour points to consider
    pub min_contour_points: usize,
    /// Maximum contour points (downsample if larger)
    pub max_contour_points: usize,
}

impl Default for DetectionConfig {
    fn default() -> Self {
        Self {
            min_area_fraction: 0.002,
            max_area_fraction: 0.35,
            min_roundness: 0.3,
            binary_threshold: 200,
            invert: false,
            min_contour_points: 4,
            max_contour_points: 32,
        }
    }
}

/// The bubble detector performs connected-component analysis
/// to find potential speech bubble regions in comic page images.
pub struct BubbleDetector {
    config: DetectionConfig,
}

impl BubbleDetector {
    pub fn new(config: DetectionConfig) -> Self {
        Self { config }
    }

    /// Detect bubbles in a page image.
    /// Returns a list of bubble candidates sorted by area (largest first).
    pub fn detect(&self, image: &DynamicImage) -> AppResult<Vec<BubbleCandidate>> {
        let (width, height) = (image.width() as f64, image.height() as f64);
        let total_area = width * height;

        // Step 1: Convert to grayscale
        let gray = image.to_luma8();

        // Step 2: Apply adaptive threshold to create binary image
        // White regions (high pixel values) = potential bubble backgrounds
        let binary = self.binarize(&gray);

        // Step 3: Find connected components (white regions)
        let components = self.find_connected_components(&binary);

        // Step 4: Filter and extract bubble candidates
        let mut bubbles: Vec<BubbleCandidate> = components
            .into_iter()
            .filter_map(|comp| {
                let area = comp.pixels.len() as f64;
                let area_fraction = area / total_area;

                // Filter by area
                if area_fraction < self.config.min_area_fraction
                    || area_fraction > self.config.max_area_fraction
                {
                    return None;
                }

                // Compute bounding box
                let (min_x, max_x, min_y, max_y) = comp.pixels.iter().fold(
                    (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
                    |(mx, mx2, my, my2), &(x, y)| (mx.min(x), mx2.max(x), my.min(y), my2.max(y)),
                );

                let bbox_w = (max_x - min_x).max(1.0);
                let bbox_h = (max_y - min_y).max(1.0);
                let aspect_ratio = bbox_w / bbox_h;

                // Compute center
                let cx = (min_x + max_x) / 2.0;
                let cy = (min_y + max_y) / 2.0;

                // Compute roundness: 4*pi*area / perimeter^2
                // Approximate perimeter by analyzing contour
                let contour = self.extract_contour(&comp.pixels);
                let perimeter = self.compute_perimeter(&contour);
                let roundness = if perimeter > 0.0 {
                    (4.0 * std::f64::consts::PI * area) / (perimeter * perimeter)
                } else {
                    0.0
                };

                // Filter by roundness
                if roundness < self.config.min_roundness {
                    return None;
                }

                // Normalize contour to fraction
                let contour_norm: Vec<[f64; 2]> = contour
                    .iter()
                    .map(|&(x, y)| [x / width, y / height])
                    .collect();

                // Compute confidence based on roundness and size
                let confidence =
                    (roundness.min(1.0) * 0.6 + (area_fraction * 50.0).min(0.4)).min(1.0);

                Some(BubbleCandidate {
                    bubble_index: 0, // Will be set by caller
                    bubble_type: BubbleType::Unknown,
                    bbox: [
                        min_x / width,
                        min_y / height,
                        bbox_w / width,
                        bbox_h / height,
                    ],
                    center: [cx / width, cy / height],
                    area_fraction,
                    contour: contour_norm,
                    confidence,
                    aspect_ratio,
                    roundness,
                })
            })
            .collect();

        // Sort by area (largest first) and assign indices
        bubbles.sort_by(|a, b| {
            b.area_fraction
                .partial_cmp(&a.area_fraction)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for (i, bubble) in bubbles.iter_mut().enumerate() {
            bubble.bubble_index = i as u32;
        }

        Ok(bubbles)
    }

    /// Binarize the grayscale image using manual thresholding
    fn binarize(&self, gray: &GrayImage) -> GrayImage {
        let (w, h) = gray.dimensions();
        let mut binary = GrayImage::new(w, h);

        for (x, y, pixel) in binary.enumerate_pixels_mut() {
            let p = gray.get_pixel(x, y)[0];
            pixel[0] = if self.config.invert {
                // Inverted: dark pixels become white (for dark-background manga)
                if p <= self.config.binary_threshold {
                    255
                } else {
                    0
                }
            } else {
                // Normal: bright pixels stay white (bubble interiors)
                if p >= self.config.binary_threshold {
                    255
                } else {
                    0
                }
            };
        }

        binary
    }

    /// Find connected components in a binary image using flood-fill.
    /// Only finds white (255) components.
    fn find_connected_components(&self, binary: &GrayImage) -> Vec<Component> {
        let (w, h) = binary.dimensions();
        let mut visited = vec![false; (w * h) as usize];
        let mut components = Vec::new();

        for y in 0..h {
            for x in 0..w {
                let idx = (y * w + x) as usize;
                if visited[idx] || binary.get_pixel(x, y)[0] < 128 {
                    continue;
                }

                // Flood fill to find all connected white pixels
                let mut stack = vec![(x as f64, y as f64)];
                let mut pixels = Vec::new();
                visited[idx] = true;

                while let Some((px, py)) = stack.pop() {
                    pixels.push((px, py));

                    for (dx, dy) in &[(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        let nx = px + dx;
                        let ny = py + dy;

                        if nx >= 0.0 && nx < w as f64 && ny >= 0.0 && ny < h as f64 {
                            let nidx = (ny as u32 * w + nx as u32) as usize;
                            if !visited[nidx] && binary.get_pixel(nx as u32, ny as u32)[0] >= 128 {
                                visited[nidx] = true;
                                stack.push((nx, ny));
                            }
                        }
                    }
                }

                if pixels.len() > 10 {
                    // Minimum 10 pixels to be considered
                    components.push(Component { pixels });
                }
            }
        }

        components
    }

    /// Extract contour points from a set of edge pixels.
    /// Simplified: takes boundary pixels (pixels with at least one non-white neighbor).
    fn extract_contour(&self, pixels: &[(f64, f64)]) -> Vec<(f64, f64)> {
        if pixels.len() < 4 {
            return pixels.to_vec();
        }

        // Use convex hull approximation: just take the outer boundary
        // For simplicity, find min/max in each quadrant direction
        let mut contour: Vec<(f64, f64)> = Vec::new();

        // Sort by angle from center to get boundary order
        let cx = pixels.iter().map(|p| p.0).sum::<f64>() / pixels.len() as f64;
        let cy = pixels.iter().map(|p| p.1).sum::<f64>() / pixels.len() as f64;

        let mut sorted_pixels: Vec<(f64, f64, f64)> = pixels
            .iter()
            .map(|&(x, y)| {
                let angle = (y - cy).atan2(x - cx);
                (x, y, angle)
            })
            .collect();

        sorted_pixels.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));

        // Downsample to max_contour_points
        let step = (sorted_pixels.len() / self.config.max_contour_points).max(1);
        for chunk in sorted_pixels.chunks(step) {
            let avg_x = chunk.iter().map(|p| p.0).sum::<f64>() / chunk.len() as f64;
            let avg_y = chunk.iter().map(|p| p.1).sum::<f64>() / chunk.len() as f64;
            contour.push((avg_x, avg_y));
        }

        if contour.len() < self.config.min_contour_points {
            // If too few points, just return downsampled boundary
            let step2 = (pixels.len() / self.config.max_contour_points).max(1);
            contour = pixels.iter().step_by(step2).copied().collect();
        }

        contour
    }

    /// Compute perimeter from contour points
    fn compute_perimeter(&self, contour: &[(f64, f64)]) -> f64 {
        if contour.len() < 2 {
            return 0.0;
        }

        let mut perimeter = 0.0;
        for i in 0..contour.len() {
            let j = (i + 1) % contour.len();
            let dx = contour[j].0 - contour[i].0;
            let dy = contour[j].1 - contour[i].1;
            perimeter += (dx * dx + dy * dy).sqrt();
        }

        perimeter
    }
}

/// Internal: connected component
struct Component {
    pixels: Vec<(f64, f64)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detector_default_config() {
        let config = DetectionConfig::default();
        assert!(config.min_area_fraction > 0.0);
        assert!(config.min_roundness > 0.0);
    }

    #[test]
    fn test_detect_on_blank_image() {
        let img = DynamicImage::new_luma8(100, 100);
        let detector = BubbleDetector::new(DetectionConfig::default());
        let bubbles = detector.detect(&img).unwrap();
        // A blank image should have no detectable bubbles
        assert!(bubbles.is_empty());
    }

    #[test]
    fn test_binarize_inversion() {
        let config = DetectionConfig {
            invert: true,
            ..Default::default()
        };
        let detector = BubbleDetector::new(config);
        let gray = GrayImage::new(50, 50);
        let binary = detector.binarize(&gray);
        assert_eq!(binary.dimensions(), (50, 50));
    }

    #[test]
    fn test_find_components_empty() {
        let detector = BubbleDetector::new(DetectionConfig::default());
        let binary = GrayImage::new(20, 20);
        let components = detector.find_connected_components(&binary);
        assert!(components.is_empty());
    }

    #[test]
    fn test_perimeter() {
        let detector = BubbleDetector::new(DetectionConfig::default());
        // Square of side 10
        let contour = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let perimeter = detector.compute_perimeter(&contour);
        assert!((perimeter - 40.0).abs() < 0.01);
    }
}
