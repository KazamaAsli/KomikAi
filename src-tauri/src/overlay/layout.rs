use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::overlay::font::FontConfig;
use crate::overlay::style::OverlayStyle;
use crate::overlay::OverlayRegion;

/// Text alignment within a bubble
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
    Justify,
}

impl Default for TextAlignment {
    fn default() -> Self {
        Self::Center
    }
}

/// Vertical text alignment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerticalAlignment {
    Top,
    Middle,
    Bottom,
}

impl Default for VerticalAlignment {
    fn default() -> Self {
        Self::Middle
    }
}

/// Layout configuration for text rendering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub alignment: TextAlignment,
    pub vertical_alignment: VerticalAlignment,
    pub padding: f64,
    pub max_scale_reduction: f64,
    pub line_height: f64,
    pub letter_spacing: f64,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            alignment: TextAlignment::Center,
            vertical_alignment: VerticalAlignment::Middle,
            padding: 4.0,
            max_scale_reduction: 0.5,
            line_height: 1.4,
            letter_spacing: 0.5,
        }
    }
}

/// Simple character width estimation based on font size
fn estimate_char_width(c: char, font_size: f64) -> f64 {
    let base = font_size * 0.6;
    match c {
        // Wide characters (CJK, full-width)
        '\u{4E00}'..='\u{9FFF}'
        | '\u{3400}'..='\u{4DBF}'
        | '\u{3040}'..='\u{309F}'
        | '\u{30A0}'..='\u{30FF}'
        | '\u{AC00}'..='\u{D7AF}'
        | '\u{FF01}'..='\u{FF60}'
        | '\u{3000}'..='\u{303F}' => base * 1.8,
        // Wide punctuation (em dash, ellipsis — not covered by CJK range above)
        '—' | '…' => base * 1.5,
        // Narrow characters
        'i' | 'I' | 'l' | '1' | '!' | '|' => base * 0.5,
        // Space
        ' ' => base * 0.5,
        // Default
        _ => base,
    }
}

/// Estimate text width for a given string at a given font size
pub fn estimate_text_width(text: &str, font_size: f64) -> f64 {
    text.chars()
        .map(|c| estimate_char_width(c, font_size))
        .sum()
}

/// Estimate text height at a given font size (single line)
pub fn estimate_line_height(font_size: f64, line_height: f64) -> f64 {
    font_size * line_height
}

/// Word-wrap text to fit within a given width
fn word_wrap(text: &str, max_width: f64, font_size: f64) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();
    let mut current_width;

    // Split into words (handle CJK characters as individual "words")
    let mut words = Vec::new();
    for c in text.chars() {
        if c == ' ' || c == '\n' {
            if !current_line.is_empty() {
                words.push(current_line.clone());
                current_line.clear();
            }
            if c == '\n' {
                words.push("\n".to_string());
            }
            continue;
        }
        // Treat CJK as individual characters
        if is_cjk(c) {
            if !current_line.is_empty() {
                words.push(current_line.clone());
                current_line.clear();
            }
            words.push(c.to_string());
        } else {
            current_line.push(c);
        }
    }
    if !current_line.is_empty() {
        words.push(current_line);
    }
    current_line = String::new();
    current_width = 0.0;

    for word in &words {
        if word == "\n" {
            if !current_line.is_empty() {
                lines.push(current_line.trim().to_string());
                current_line = String::new();
            } else {
                lines.push(String::new());
            }
            current_width = 0.0;
            continue;
        }

        let word_width = estimate_text_width(word, font_size);

        if current_width + word_width > max_width && !current_line.is_empty() {
            lines.push(current_line.trim().to_string());
            current_line = word.clone();
            current_width = word_width;
        } else {
            if !current_line.is_empty() {
                current_line.push(' ');
                current_width += estimate_char_width(' ', font_size);
            }
            current_line.push_str(word);
            current_width += word_width;
        }
    }

    if !current_line.is_empty() {
        lines.push(current_line.trim().to_string());
    }

    if lines.is_empty() && !text.is_empty() {
        lines.push(text.to_string());
    }

    lines
}

fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' |
        '\u{3040}'..='\u{309F}' | '\u{30A0}'..='\u{30FF}' |
        '\u{AC00}'..='\u{D7AF}' | '\u{FF01}'..='\u{FF60}' |
        '\u{3000}'..='\u{303F}'
    )
}

/// Compute optimal font size to fit text within a given bounding box
fn compute_optimal_font_size(
    text: &str,
    max_width: f64,
    max_height: f64,
    config: &LayoutConfig,
    font_config: &FontConfig,
) -> (f64, Vec<String>) {
    let padding = config.padding * 2.0;
    let available_width = (max_width - padding).max(10.0);
    let available_height = (max_height - padding).max(10.0);

    let mut font_size = font_config.font_size;
    let min_size = font_config.min_font_size;
    let max_size = font_config.max_font_size;
    let reduction_factor = config.max_scale_reduction;

    // Try to find the best font size (binary search for efficiency)
    let mut low = min_size;
    let mut high = max_size.min(font_size);
    let mut best_lines = Vec::new();
    let mut best_size = min_size;

    for _ in 0..12 {
        // Binary search iterations
        let mid = (low + high) / 2.0;
        let lines = word_wrap(text, available_width, mid);
        let total_height = lines.len() as f64 * estimate_line_height(mid, config.line_height);

        if total_height <= available_height && mid > best_size {
            best_size = mid;
            best_lines = lines.clone();
            low = mid + 0.5;
        } else {
            high = mid - 0.5;
        }
    }

    // If even the minimum size doesn't fit, use min size with overflow
    if best_lines.is_empty() {
        font_size = min_size;
        best_lines = word_wrap(text, available_width, font_size);
    }

    // Clamp to max reduction
    if best_size < font_config.font_size * reduction_factor {
        best_size = font_config.font_size * reduction_factor;
        best_lines = word_wrap(text, available_width, best_size);
    }

    (best_size, best_lines)
}

/// Layout engine result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutResult {
    pub font_size: f64,
    pub lines: Vec<String>,
    pub overflow: bool,
    pub scale_factor: f64,
    pub total_width: f64,
    pub total_height: f64,
    pub line_count: u32,
}

/// Compute text layout for a single overlay region
pub fn compute_region_layout(
    region: &OverlayRegion,
    config: &LayoutConfig,
    style: &OverlayStyle,
) -> LayoutResult {
    let max_width = region.bbox_width;
    let max_height = region.bbox_height;

    if max_width <= 0.0 || max_height <= 0.0 || region.translated_text.is_empty() {
        return LayoutResult {
            font_size: style.font.min_font_size,
            lines: vec![region.translated_text.clone()],
            overflow: true,
            scale_factor: 1.0,
            total_width: 0.0,
            total_height: 0.0,
            line_count: if region.translated_text.is_empty() {
                0
            } else {
                1
            },
        };
    }

    let (font_size, lines) = compute_optimal_font_size(
        &region.translated_text,
        max_width,
        max_height,
        config,
        &style.font,
    );

    let line_count = lines.len() as u32;
    let total_width = lines
        .iter()
        .map(|l| estimate_text_width(l, font_size))
        .fold(0.0, f64::max);
    let total_height = line_count as f64 * estimate_line_height(font_size, config.line_height);

    let overflow = total_height > max_height || total_width > max_width;
    let scale_factor = if overflow {
        (max_width / total_width)
            .min(max_height / total_height)
            .min(1.0)
    } else {
        1.0
    };

    LayoutResult {
        font_size,
        lines,
        overflow,
        scale_factor,
        total_width,
        total_height,
        line_count,
    }
}

/// Layout engine for processing multiple regions
#[derive(Debug, Default)]
pub struct LayoutEngine {
    cache: HashMap<String, LayoutResult>,
}

impl LayoutEngine {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Compute layout for a region, with caching
    pub fn layout_region(
        &mut self,
        region: &OverlayRegion,
        config: &LayoutConfig,
        style: &OverlayStyle,
    ) -> LayoutResult {
        let cache_key = format!(
            "{}_{}_{:.1}_{:.1}_{:.1}",
            region.translated_text,
            region.region_index,
            region.bbox_width,
            region.bbox_height,
            style.font.font_size,
        );

        if let Some(cached) = self.cache.get(&cache_key) {
            return cached.clone();
        }

        let result = compute_region_layout(region, config, style);
        self.cache.insert(cache_key, result.clone());
        result
    }

    /// Clear the layout cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
}
