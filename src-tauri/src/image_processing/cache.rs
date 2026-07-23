use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::image_processing::config::InpaintingBackend;
use crate::image_processing::ProcessedPage;

/// Cache entry with TTL
struct CacheEntry {
    page: ProcessedPage,
    created_at: Instant,
}

/// Cache statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingCacheStats {
    pub entries: usize,
    pub estimated_memory_bytes: u64,
    pub hit_count: u64,
    pub miss_count: u64,
}

/// Cache for processed (inpainted) comic pages
pub struct ProcessingCache {
    entries: HashMap<String, CacheEntry>,
    ttl: Duration,
    max_entries: usize,
    max_memory_bytes: u64,
    hit_count: u64,
    miss_count: u64,
}

impl Default for ProcessingCache {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessingCache {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            ttl: Duration::from_secs(3600),
            max_entries: 100,
            max_memory_bytes: 512 * 1024 * 1024,
            hit_count: 0,
            miss_count: 0,
        }
    }

    /// Generate cache key from page hash, processing config, and backend
    pub fn generate_key(
        page_hash: &str,
        backend: InpaintingBackend,
        mask_padding: u32,
        preserve_outlines: bool,
    ) -> String {
        format!(
            "img_proc:v1:{}:{}:{}:{}",
            page_hash,
            backend.as_str(),
            mask_padding,
            preserve_outlines,
        )
    }

    /// Get cached processed page
    pub fn get(&mut self, key: &str) -> Option<ProcessedPage> {
        self.evict_expired();

        if let Some(entry) = self.entries.get(key) {
            if entry.created_at.elapsed() < self.ttl {
                self.hit_count += 1;
                return Some(entry.page.clone());
            }
            self.entries.remove(key);
        }
        self.miss_count += 1;
        None
    }

    /// Insert processed page into cache
    pub fn insert(&mut self, key: String, page: ProcessedPage) {
        if self.entries.len() >= self.max_entries {
            self.evict_lru();
        }

        let entry_size = page.stats.memory_estimate_bytes;
        if self.estimate_memory_usage() + entry_size > self.max_memory_bytes {
            self.evict_by_memory(entry_size);
        }

        self.entries.insert(
            key,
            CacheEntry {
                page,
                created_at: Instant::now(),
            },
        );
    }

    /// Check if key exists without moving it
    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// Clear all cached entries
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Get cache statistics
    pub fn stats(&self) -> ProcessingCacheStats {
        let estimated = self.estimate_memory_usage();
        ProcessingCacheStats {
            entries: self.entries.len(),
            estimated_memory_bytes: estimated,
            hit_count: self.hit_count,
            miss_count: self.miss_count,
        }
    }

    fn estimate_memory_usage(&self) -> u64 {
        self.entries
            .values()
            .map(|e| e.page.stats.memory_estimate_bytes)
            .sum()
    }

    fn evict_expired(&mut self) {
        let now = Instant::now();
        self.entries
            .retain(|_, entry| now - entry.created_at < self.ttl);
    }

    fn evict_lru(&mut self) {
        if let Some(oldest_key) = self
            .entries
            .iter()
            .min_by_key(|(_, entry)| entry.created_at)
            .map(|(key, _)| key.clone())
        {
            self.entries.remove(&oldest_key);
        }
    }

    fn evict_by_memory(&mut self, needed: u64) {
        let mut freed = 0u64;
        let mut keys_with_time: Vec<(String, Instant)> = self
            .entries
            .iter()
            .map(|(key, entry)| (key.clone(), entry.created_at))
            .collect();

        keys_with_time.sort_by_key(|(_, time)| *time);

        for (key, _) in keys_with_time {
            if freed >= needed {
                break;
            }
            if let Some(entry) = self.entries.remove(&key) {
                freed += entry.page.stats.memory_estimate_bytes;
            }
        }
    }
}
