use serde::{Deserialize, Serialize};

/// Display mode for translation overlay
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    /// Show only translated text overlay
    OverlayOnly,
    /// Semi-transparent overlay with background
    SemiTransparent,
    /// Solid background box behind text
    BackgroundBox,
    /// Debug mode showing all detection data
    Debug,
}

impl Default for DisplayMode {
    #[inline]
    fn default() -> Self {
        Self::SemiTransparent
    }
}

impl DisplayMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OverlayOnly => "overlay_only",
            Self::SemiTransparent => "semi_transparent",
            Self::BackgroundBox => "background_box",
            Self::Debug => "debug",
        }
    }

    pub fn from_str_value(s: &str) -> Self {
        match s {
            "overlay_only" => Self::OverlayOnly,
            "semi_transparent" => Self::SemiTransparent,
            "background_box" => Self::BackgroundBox,
            "debug" => Self::Debug,
            _ => Self::default(),
        }
    }
}

/// Global overlay configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayConfig {
    /// Display mode
    pub display_mode: DisplayMode,
    /// Whether overlay is enabled
    pub enabled: bool,
    /// Opacity for semi-transparent mode (0.0 - 1.0)
    pub opacity: f64,
    /// Whether to show original text alongside translation
    pub show_original: bool,
    /// Whether to auto-translate on page open
    pub auto_translate: bool,
    /// Line height multiplier
    pub line_height: f64,
    /// Letter spacing in pixels
    pub letter_spacing: f64,
    /// Padding inside bubble (pixels, normalized)
    pub padding: f64,
    /// Maximum scale reduction for text to fit in bubble
    pub max_scale_reduction: f64,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            display_mode: DisplayMode::SemiTransparent,
            enabled: true,
            opacity: 0.85,
            show_original: false,
            auto_translate: false,
            line_height: 1.4,
            letter_spacing: 0.5,
            padding: 4.0,
            max_scale_reduction: 0.5,
        }
    }
}
