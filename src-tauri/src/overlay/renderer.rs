use std::sync::Arc;
use tokio::sync::Mutex;

use crate::error::AppResult;
use crate::overlay::cache::{OverlayCache, OverlayCacheStats};
use crate::overlay::config::{DisplayMode, OverlayConfig};
use crate::overlay::debug::{DebugOverlayData, DebugOverlayRenderer};
use crate::overlay::layout::{LayoutConfig, LayoutEngine, LayoutResult};
use crate::overlay::positioning::{PageDimensions, PositionedOverlay, PositioningEngine, Viewport};
use crate::overlay::style::OverlayStyle;
use crate::overlay::{OverlayRegion, OverlayRenderStats, PageOverlayData, TextLayoutInfo};

/// Aggregated overlay data for rendering
#[derive(Debug, Clone, serde::Serialize)]
pub struct AggregatedOverlayData {
    pub page_overlay: PageOverlayData,
    pub debug_data: Option<DebugOverlayData>,
    pub render_stats: OverlayRenderStats,
}

/// Main overlay renderer that orchestrates the overlay pipeline
pub struct OverlayRenderer {
    pub layout_engine: Arc<Mutex<LayoutEngine>>,
    pub cache: Arc<Mutex<OverlayCache>>,
    pub config: Arc<Mutex<OverlayConfig>>,
    pub style: Arc<Mutex<OverlayStyle>>,
}

impl OverlayRenderer {
    pub fn new(config: OverlayConfig, style: OverlayStyle) -> Self {
        Self {
            layout_engine: Arc::new(Mutex::new(LayoutEngine::new())),
            cache: Arc::new(Mutex::new(OverlayCache::new())),
            config: Arc::new(Mutex::new(config)),
            style: Arc::new(Mutex::new(style)),
        }
    }

    /// Process regions with the layout engine
    pub async fn compute_layouts(
        &self,
        regions: &[OverlayRegion],
    ) -> AppResult<Vec<OverlayRegion>> {
        let config = self.config.lock().await;
        let style = self.style.lock().await;
        let mut engine = self.layout_engine.lock().await;

        let layout_config = LayoutConfig {
            padding: config.padding,
            max_scale_reduction: config.max_scale_reduction,
            line_height: config.line_height,
            letter_spacing: config.letter_spacing,
            ..Default::default()
        };

        let mut processed_regions = Vec::new();
        for region in regions {
            let layout = engine.layout_region(region, &layout_config, &style);
            let mut processed = region.clone();
            processed.layout = Some(TextLayoutInfo {
                font_size: layout.font_size,
                line_count: layout.line_count,
                lines: layout.lines.clone(),
                overflow: layout.overflow,
                scale_factor: layout.scale_factor,
                render_width: layout.total_width,
                render_height: layout.total_height,
            });
            processed_regions.push(processed);
        }

        Ok(processed_regions)
    }

    /// Prepare overlay data for a page
    pub async fn prepare_overlay_data(
        &self,
        page_id: i64,
        page_width: i64,
        page_height: i64,
        regions: Vec<OverlayRegion>,
    ) -> AppResult<AggregatedOverlayData> {
        let start = std::time::Instant::now();
        let display_mode = self.config.lock().await.display_mode;

        // Compute layouts
        let layout_start = std::time::Instant::now();
        let processed_regions = if !regions.is_empty() {
            self.compute_layouts(&regions).await?
        } else {
            regions
        };
        let layout_time = layout_start.elapsed().as_secs_f64() * 1000.0;

        // Generate debug data if in debug mode
        let debug_data = if display_mode == DisplayMode::Debug {
            let empty_layouts: Vec<Option<LayoutResult>> =
                processed_regions.iter().map(|_| None).collect();
            let debug =
                DebugOverlayRenderer::generate_debug_data(&processed_regions, &empty_layouts);
            Some(debug)
        } else {
            None
        };

        let total_time = start.elapsed().as_secs_f64() * 1000.0;
        let cache_size = self.cache.lock().await.stats().estimated_memory_bytes;

        let stats = OverlayRenderStats {
            total_regions: processed_regions.len(),
            rendered_regions: processed_regions.len(),
            layout_time_ms: layout_time,
            total_processing_time_ms: total_time,
            cache_hit: false,
            memory_estimate_bytes: cache_size,
        };

        Ok(AggregatedOverlayData {
            page_overlay: PageOverlayData {
                page_id,
                page_width,
                page_height,
                regions: processed_regions,
                display_mode,
            },
            debug_data,
            render_stats: stats,
        })
    }

    /// Get overlay cache stats
    pub async fn get_cache_stats(&self) -> OverlayCacheStats {
        self.cache.lock().await.stats()
    }

    /// Clear overlay cache
    pub async fn clear_cache(&self) {
        let mut cache = self.cache.lock().await;
        cache.clear();
        let mut engine = self.layout_engine.lock().await;
        engine.clear_cache();
    }

    /// Update overlay configuration
    pub async fn update_config(&self, config: OverlayConfig) {
        let mut current = self.config.lock().await;
        *current = config;
    }

    /// Update overlay style
    pub async fn update_style(&self, style: OverlayStyle) {
        let mut current = self.style.lock().await;
        *current = style;
    }

    /// Get current overlay configuration
    pub async fn get_config(&self) -> OverlayConfig {
        self.config.lock().await.clone()
    }

    /// Get current overlay style
    pub async fn get_style(&self) -> OverlayStyle {
        self.style.lock().await.clone()
    }
}

/// Compose frontend-ready overlay data with CSS-friendly positions
pub fn compose_overlay_css_data(
    regions: &[OverlayRegion],
    viewport: &Viewport,
    page: &PageDimensions,
    config: &OverlayConfig,
) -> Vec<PositionedOverlay> {
    let positions = PositioningEngine::compute_all_positions(regions, viewport, page);

    // In debug mode, make all overlays visible even outside viewport
    if config.display_mode == DisplayMode::Debug {
        positions
            .into_iter()
            .map(|mut p| {
                p.visible = true;
                p
            })
            .collect()
    } else {
        positions
    }
}
