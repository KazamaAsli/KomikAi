use serde::{Deserialize, Serialize};

use crate::overlay::OverlayRegion;

/// Transform information for a positioned overlay element
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionedOverlay {
    pub region: OverlayRegion,
    /// Absolute pixel position on screen
    pub screen_x: f64,
    pub screen_y: f64,
    pub screen_width: f64,
    pub screen_height: f64,
    /// Rotation in degrees
    pub rotation: f64,
    /// Z-index for stacking
    pub z_index: u32,
    /// Whether this overlay is visible (within viewport)
    pub visible: bool,
}

/// Viewport information for positioning calculations
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub zoom: f64,
}

impl Viewport {
    pub fn new(x: f64, y: f64, width: f64, height: f64, zoom: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
            zoom,
        }
    }
}

/// Page image dimensions
#[derive(Debug, Clone, Copy)]
pub struct PageDimensions {
    pub width: f64,
    pub height: f64,
}

/// Positioning engine that converts bubble coordinates to screen coordinates
#[derive(Debug, Default)]
pub struct PositioningEngine;

impl PositioningEngine {
    /// Compute screen position for a region given viewport and page dimensions
    pub fn compute_screen_position(
        region: &OverlayRegion,
        viewport: &Viewport,
        _page: &PageDimensions,
    ) -> PositionedOverlay {
        // Calculate scale factors
        let scale_x = viewport.zoom;
        let scale_y = viewport.zoom;

        // Position relative to viewport
        let screen_x = (region.bbox_x * scale_x) - viewport.x;
        let screen_y = (region.bbox_y * scale_y) - viewport.y;
        let screen_width = region.bbox_width * scale_x;
        let screen_height = region.bbox_height * scale_y;

        // Check visibility (with margin for overflow)
        let visible = screen_x + screen_width > -50.0
            && screen_y + screen_height > -50.0
            && screen_x < viewport.width + 50.0
            && screen_y < viewport.height + 50.0;

        PositionedOverlay {
            region: region.clone(),
            screen_x,
            screen_y,
            screen_width,
            screen_height,
            rotation: region.rotation,
            z_index: 10,
            visible,
        }
    }

    /// Compute screen positions for all regions
    pub fn compute_all_positions(
        regions: &[OverlayRegion],
        viewport: &Viewport,
        _page: &PageDimensions,
    ) -> Vec<PositionedOverlay> {
        regions
            .iter()
            .enumerate()
            .map(|(i, region)| {
                let mut pos = Self::compute_screen_position(region, viewport, _page);
                pos.z_index = 10 + (i as u32);
                pos
            })
            .collect()
    }

    /// Check if two overlays overlap (for collision detection)
    pub fn overlaps(a: &PositionedOverlay, b: &PositionedOverlay) -> bool {
        let a_right = a.screen_x + a.screen_width;
        let a_bottom = a.screen_y + a.screen_height;
        let b_right = b.screen_x + b.screen_width;
        let b_bottom = b.screen_y + b.screen_height;

        !(a.screen_x >= b_right
            || a_right <= b.screen_x
            || a.screen_y >= b_bottom
            || a_bottom <= b.screen_y)
    }

    /// Compute overlap area between two overlays
    pub fn overlap_area(a: &PositionedOverlay, b: &PositionedOverlay) -> f64 {
        if !Self::overlaps(a, b) {
            return 0.0;
        }

        let x_overlap = (a.screen_x + a.screen_width).min(b.screen_x + b.screen_width)
            - a.screen_x.max(b.screen_x);
        let y_overlap = (a.screen_y + a.screen_height).min(b.screen_y + b.screen_height)
            - a.screen_y.max(b.screen_y);

        x_overlap * y_overlap
    }
}
