use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::overlay::layout::LayoutResult;
use crate::overlay::OverlayRegion;

/// Cache entry with timestamp for TTL-based invalidation
#[derive(Debug, Clone)]
struct CacheEntry<T> {
    data: T,
    created: Instant,
}

impl<T> CacheEntry<T> {
    fn new(data: T) -> Self {
        Self {
            data,
            created: Instant::now(),
        }
    }

    fn is_expired(&self, ttl: Duration) -> bool {
        self.created.elapsed() > ttl
    }
}

/// Overlay cache statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayCacheStats {
    pub layout_cache_size: usize,
    pub position_cache_size: usize,
    pub font_cache_size: usize,
    pub hits: u64,
    pub misses: u64,
    pub hit_rate: f64,
    pub estimated_memory_bytes: u64,
}

/// Font rendering cache key
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct FontCacheKey {
    text: String,
    font_family: String,
    font_size: u64, // store as u64 millipixels to avoid float comparison issues
    font_weight: String,
}

impl FontCacheKey {
    pub fn new(text: &str, font_family: &str, font_size: f64, font_weight: &str) -> Self {
        Self {
            text: text.to_string(),
            font_family: font_family.to_string(),
            font_size: (font_size * 1000.0) as u64,
            font_weight: font_weight.to_string(),
        }
    }
}

/// Position cache key
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct PositionCacheKey {
    region_id: i64,
    zoom_x: u64,
    zoom_y: u64,
    viewport_x: u64,
    viewport_y: u64,
}

/// Overlay cache system
#[derive(Debug)]
pub struct OverlayCache {
    /// Layout computation cache
    layout_cache: HashMap<String, CacheEntry<LayoutResult>>,
    /// Font rendering cache
    font_cache: HashMap<FontCacheKey, CacheEntry<String>>,
    /// Position cache
    position_cache: HashMap<PositionCacheKey, CacheEntry<OverlayRegion>>,
    /// Cache TTL
    ttl: Duration,
    /// Stats
    hits: u64,
    misses: u64,
}

impl OverlayCache {
    pub fn new() -> Self {
        Self {
            layout_cache: HashMap::new(),
            font_cache: HashMap::new(),
            position_cache: HashMap::new(),
            ttl: Duration::from_secs(300), // 5 minutes default
            hits: 0,
            misses: 0,
        }
    }

    pub fn with_ttl(ttl_secs: u64) -> Self {
        Self {
            ttl: Duration::from_secs(ttl_secs),
            ..Self::new()
        }
    }

    /// Get cached layout result
    pub fn get_layout(&mut self, key: &str) -> Option<LayoutResult> {
        if let Some(entry) = self.layout_cache.get(key) {
            if !entry.is_expired(self.ttl) {
                self.hits += 1;
                return Some(entry.data.clone());
            }
            self.layout_cache.remove(key);
        }
        self.misses += 1;
        None
    }

    /// Insert layout result into cache
    pub fn insert_layout(&mut self, key: String, result: LayoutResult) {
        self.layout_cache.insert(key, CacheEntry::new(result));
    }

    /// Get cached font rendering
    pub fn get_font(&mut self, key: &FontCacheKey) -> Option<String> {
        if let Some(entry) = self.font_cache.get(key) {
            if !entry.is_expired(self.ttl) {
                self.hits += 1;
                return Some(entry.data.clone());
            }
            self.font_cache.remove(key);
        }
        self.misses += 1;
        None
    }

    /// Insert font rendering into cache
    pub fn insert_font(&mut self, key: FontCacheKey, data: String) {
        self.font_cache.insert(key, CacheEntry::new(data));
    }

    /// Clear all caches
    pub fn clear(&mut self) {
        self.layout_cache.clear();
        self.font_cache.clear();
        self.position_cache.clear();
    }

    /// Evict expired entries
    pub fn evict_expired(&mut self) {
        self.layout_cache
            .retain(|_, entry| !entry.is_expired(self.ttl));
        self.font_cache
            .retain(|_, entry| !entry.is_expired(self.ttl));
        self.position_cache
            .retain(|_, entry| !entry.is_expired(self.ttl));
    }

    /// Get cache statistics
    pub fn stats(&self) -> OverlayCacheStats {
        let total_accesses = self.hits + self.misses;
        let hit_rate = if total_accesses > 0 {
            self.hits as f64 / total_accesses as f64
        } else {
            0.0
        };

        let estimated_memory = (self.layout_cache.len() * 512) as u64   // ~512 bytes per layout entry
            + (self.font_cache.len() * 256) as u64    // ~256 bytes per font entry
            + (self.position_cache.len() * 128) as u64; // ~128 bytes per position entry

        OverlayCacheStats {
            layout_cache_size: self.layout_cache.len(),
            position_cache_size: self.position_cache.len(),
            font_cache_size: self.font_cache.len(),
            hits: self.hits,
            misses: self.misses,
            hit_rate,
            estimated_memory_bytes: estimated_memory,
        }
    }
}

impl Default for OverlayCache {
    fn default() -> Self {
        Self::new()
    }
}
