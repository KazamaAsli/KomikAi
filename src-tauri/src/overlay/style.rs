use serde::{Deserialize, Serialize};

use crate::overlay::font::FontConfig;

/// Text color configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl TextColor {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn white() -> Self {
        Self::new(255, 255, 255, 255)
    }

    pub fn black() -> Self {
        Self::new(0, 0, 0, 255)
    }

    pub fn to_css_rgba(&self) -> String {
        format!(
            "rgba({}, {}, {}, {})",
            self.r,
            self.g,
            self.b,
            self.a as f64 / 255.0
        )
    }

    pub fn to_css_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl Default for TextColor {
    fn default() -> Self {
        Self::white()
    }
}

/// Outline style for text
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutlineStyle {
    pub enabled: bool,
    pub width: f64,
    pub color: TextColor,
}

impl Default for OutlineStyle {
    fn default() -> Self {
        Self {
            enabled: true,
            width: 1.5,
            color: TextColor::black(),
        }
    }
}

/// Shadow style for text or box
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowStyle {
    pub enabled: bool,
    pub offset_x: f64,
    pub offset_y: f64,
    pub blur: f64,
    pub color: TextColor,
}

impl Default for ShadowStyle {
    fn default() -> Self {
        Self {
            enabled: false,
            offset_x: 0.0,
            offset_y: 1.0,
            blur: 2.0,
            color: TextColor::new(0, 0, 0, 128),
        }
    }
}

/// Background box style
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackgroundBoxStyle {
    pub enabled: bool,
    pub color: TextColor,
    pub border_radius: f64,
    pub padding: f64,
}

impl Default for BackgroundBoxStyle {
    fn default() -> Self {
        Self {
            enabled: true,
            color: TextColor::new(0, 0, 0, 180),
            border_radius: 4.0,
            padding: 4.0,
        }
    }
}

/// Complete overlay style configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayStyle {
    pub font: FontConfig,
    pub text_color: TextColor,
    pub outline: OutlineStyle,
    pub shadow: ShadowStyle,
    pub background: BackgroundBoxStyle,
    pub opacity: f64,
    pub line_height: f64,
    pub letter_spacing: f64,
}

impl Default for OverlayStyle {
    fn default() -> Self {
        Self {
            font: FontConfig::default(),
            text_color: TextColor::white(),
            outline: OutlineStyle::default(),
            shadow: ShadowStyle::default(),
            background: BackgroundBoxStyle::default(),
            opacity: 0.85,
            line_height: 1.4,
            letter_spacing: 0.5,
        }
    }
}
