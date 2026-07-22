use serde::{Deserialize, Serialize};

/// Inpainting backend type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InpaintingBackend {
    /// Fast interpolation-based inpainting (default)
    FastInterpolation,
    /// Higher quality patch-based inpainting
    PatchMatch,
    /// Edge-aware inpainting
    EdgeAware,
}

impl Default for InpaintingBackend {
    fn default() -> Self {
        Self::FastInterpolation
    }
}

impl InpaintingBackend {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FastInterpolation => "fast_interpolation",
            Self::PatchMatch => "patch_match",
            Self::EdgeAware => "edge_aware",
        }
    }

    pub fn from_str_value(s: &str) -> Self {
        match s {
            "fast_interpolation" => Self::FastInterpolation,
            "patch_match" => Self::PatchMatch,
            "edge_aware" => Self::EdgeAware,
            _ => Self::default(),
        }
    }
}

/// Configuration for image processing engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageProcessingConfig {
    /// Whether image processing is enabled
    pub enabled: bool,
    /// Inpainting backend to use
    pub backend: InpaintingBackend,
    /// Padding around mask regions (pixels)
    pub mask_padding: u32,
    /// Edge smoothing radius
    pub edge_smoothing_radius: u32,
    /// Whether to apply noise reduction
    pub noise_reduction: bool,
    /// Whether to apply anti-aliasing
    pub anti_alias: bool,
    /// Whether to preserve bubble outlines
    pub preserve_bubble_outlines: bool,
    /// Mask feather amount (for blending edges)
    pub mask_feather: u32,
    /// Maximum image dimension for processing (downscale if larger)
    pub max_processing_dimension: u32,
    /// Whether to cache processed results
    pub cache_enabled: bool,
}

impl Default for ImageProcessingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            backend: InpaintingBackend::FastInterpolation,
            mask_padding: 2,
            edge_smoothing_radius: 3,
            noise_reduction: true,
            anti_alias: true,
            preserve_bubble_outlines: true,
            mask_feather: 4,
            max_processing_dimension: 4096,
            cache_enabled: true,
        }
    }
}
