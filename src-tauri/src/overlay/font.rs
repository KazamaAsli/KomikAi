use serde::{Deserialize, Serialize};

/// Font weight
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontWeight {
    Normal,
    Bold,
    Light,
    Medium,
    SemiBold,
}

impl FontWeight {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Bold => "bold",
            Self::Light => "light",
            Self::Medium => "medium",
            Self::SemiBold => "semibold",
        }
    }

    pub fn from_str_value(s: &str) -> Self {
        match s {
            "bold" => Self::Bold,
            "light" => Self::Light,
            "medium" => Self::Medium,
            "semibold" => Self::SemiBold,
            _ => Self::Normal,
        }
    }

    pub fn css_value(&self) -> &'static str {
        match self {
            Self::Normal => "400",
            Self::Medium => "500",
            Self::SemiBold => "600",
            Self::Bold => "700",
            Self::Light => "300",
        }
    }
}

impl Default for FontWeight {
    fn default() -> Self {
        Self::Normal
    }
}

/// Language category for font selection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontLanguage {
    Latin,
    Japanese,
    Korean,
    Chinese,
    Indonesian,
}

impl FontLanguage {
    pub fn detect(text: &str) -> Self {
        // Simple heuristic detection based on character ranges
        for c in text.chars() {
            match c {
                '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' => return Self::Chinese,
                '\u{3040}'..='\u{309F}' | '\u{30A0}'..='\u{30FF}' | '\u{FF66}'..='\u{FF9D}' => {
                    return Self::Japanese
                }
                '\u{AC00}'..='\u{D7AF}' => return Self::Korean,
                _ => {} // Check more chars before deciding
            }
        }
        // Check for accent-heavy Latin (like Indonesian)
        for c in text.chars() {
            match c {
                'ā' | 'ē' | 'ī' | 'ō' | 'ū' | 'â' | 'ê' | 'î' | 'ô' | 'û' | 'à' | 'è' | 'ì'
                | 'ò' | 'ù' | 'á' | 'é' | 'í' | 'ó' | 'ú' => return Self::Indonesian,
                _ => {}
            }
        }
        Self::Latin
    }

    /// Get default CSS font-family for this language
    pub fn default_font_family(&self) -> &'static str {
        match self {
            Self::Latin => "'Noto Sans', 'Roboto', 'Arial', sans-serif",
            Self::Japanese => "'Noto Sans JP', 'Hiragino Sans', 'Yu Gothic', sans-serif",
            Self::Korean => "'Noto Sans KR', 'Malgun Gothic', 'Apple SD Gothic Neo', sans-serif",
            Self::Chinese => "'Noto Sans SC', 'Microsoft YaHei', 'PingFang SC', sans-serif",
            Self::Indonesian => "'Noto Sans', 'Roboto', 'Arial', sans-serif",
        }
    }

    /// Get fallback font family
    pub fn fallback_font_family(&self) -> &'static str {
        match self {
            Self::Latin => "'Arial', sans-serif",
            Self::Japanese => "'Yu Gothic', 'MS PGothic', sans-serif",
            Self::Korean => "'Malgun Gothic', 'Gulim', sans-serif",
            Self::Chinese => "'Microsoft YaHei', 'SimHei', sans-serif",
            Self::Indonesian => "'Arial', sans-serif",
        }
    }
}

/// Font configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontConfig {
    /// Primary font family
    pub font_family: String,
    /// Fallback font families (comma-separated)
    pub fallback_font: String,
    /// Font size in pixels
    pub font_size: f64,
    /// Font weight
    pub font_weight: FontWeight,
    /// Minimum font size in pixels
    pub min_font_size: f64,
    /// Maximum font size in pixels
    pub max_font_size: f64,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            font_family: "'Noto Sans', 'Roboto', 'Arial', sans-serif".to_string(),
            fallback_font: "'Arial', sans-serif".to_string(),
            font_size: 14.0,
            font_weight: FontWeight::Normal,
            min_font_size: 6.0,
            max_font_size: 48.0,
        }
    }
}

impl FontConfig {
    /// Get the combined font-family CSS value with fallbacks
    pub fn font_family_css(&self) -> String {
        format!("{}, {}", self.font_family, self.fallback_font)
    }

    /// Resolve font config for a specific text
    pub fn for_text(&self, text: &str) -> Self {
        let lang = FontLanguage::detect(text);
        let mut config = self.clone();
        // Only override font if user hasn't set a custom one
        if config.font_family == FontConfig::default().font_family {
            config.font_family = lang.default_font_family().to_string();
            config.fallback_font = lang.fallback_font_family().to_string();
        }
        config
    }

    /// Clamp font size within allowed range
    pub fn clamp_font_size(&self, size: f64) -> f64 {
        size.clamp(self.min_font_size, self.max_font_size)
    }
}
