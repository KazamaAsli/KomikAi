use serde::{Deserialize, Serialize};

use super::detector::BubbleCandidate;
use super::matcher::BubbleTextMatch;

/// A complete set of bubble detection results for a single page
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BubblePageResult {
    /// Page ID that was processed
    pub page_id: i64,
    /// Page hash at time of detection
    pub page_hash: String,
    /// Hash of the OCR results used (to detect OCR changes)
    pub ocr_hash: String,
    /// Detected bubbles
    pub bubbles: Vec<BubbleCandidate>,
    /// Bubble-OCR matches
    pub matches: Vec<BubbleTextMatch>,
    /// Engine version
    pub engine_version: String,
    /// Processing time in ms
    pub processing_time_ms: u64,
}

/// Cache key for bubble detection results
#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct BubbleCacheKey {
    pub page_id: i64,
    pub page_hash: String,
    pub ocr_hash: String,
}

impl BubbleCacheKey {
    pub fn new(page_id: i64, page_hash: &str, ocr_hash: &str) -> Self {
        Self {
            page_id,
            page_hash: page_hash.to_string(),
            ocr_hash: ocr_hash.to_string(),
        }
    }
}

/// In-memory cache for bubble detection results.
/// Uses a simple HashMap with LRU-like eviction (max 50 entries).
pub struct BubbleCache {
    cache: std::collections::HashMap<BubbleCacheKey, BubblePageResult>,
    max_entries: usize,
    access_order: std::collections::VecDeque<BubbleCacheKey>,
}

impl BubbleCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            cache: std::collections::HashMap::new(),
            max_entries,
            access_order: std::collections::VecDeque::new(),
        }
    }

    /// Get cached results for a given page/ocr hash.
    pub fn get(&mut self, key: &BubbleCacheKey) -> Option<&BubblePageResult> {
        if self.cache.contains_key(key) {
            // Move to front of access order
            if let Some(pos) = self.access_order.iter().position(|k| k == key) {
                let k = self.access_order.remove(pos).unwrap();
                self.access_order.push_back(k);
            }
            self.cache.get(key)
        } else {
            None
        }
    }

    /// Insert results into cache.
    pub fn insert(&mut self, key: BubbleCacheKey, result: BubblePageResult) {
        // Evict oldest if we're at capacity
        if self.cache.len() >= self.max_entries {
            if let Some(oldest) = self.access_order.pop_front() {
                self.cache.remove(&oldest);
            }
        }

        self.access_order.push_back(key.clone());
        self.cache.insert(key, result);
    }

    /// Invalidate cache for a specific page
    pub fn invalidate(&mut self, page_id: i64) {
        let keys_to_remove: Vec<BubbleCacheKey> = self
            .cache
            .keys()
            .filter(|k| k.page_id == page_id)
            .cloned()
            .collect();

        for key in keys_to_remove {
            self.cache.remove(&key);
            self.access_order.retain(|k| k != &key);
        }
    }

    /// Clear all cached results
    pub fn clear(&mut self) {
        self.cache.clear();
        self.access_order.clear();
    }

    /// Number of cached entries
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// Returns true if the cache is empty
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }
}

impl Default for BubbleCache {
    fn default() -> Self {
        Self::new(50)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_insert_and_get() {
        let mut cache = BubbleCache::new(10);
        let key = BubbleCacheKey::new(1, "hash123", "ocr456");
        let result = BubblePageResult {
            page_id: 1,
            page_hash: "hash123".to_string(),
            ocr_hash: "ocr456".to_string(),
            bubbles: vec![],
            matches: vec![],
            engine_version: "1.0".to_string(),
            processing_time_ms: 100,
        };

        cache.insert(key.clone(), result);
        assert_eq!(cache.len(), 1);
        assert!(cache.get(&key).is_some());
    }

    #[test]
    fn test_cache_eviction() {
        let mut cache = BubbleCache::new(3);
        for i in 0..5 {
            let key = BubbleCacheKey::new(i, &format!("hash{}", i), "ocr");
            let result = BubblePageResult {
                page_id: i,
                page_hash: format!("hash{}", i),
                ocr_hash: "ocr".to_string(),
                bubbles: vec![],
                matches: vec![],
                engine_version: "1.0".to_string(),
                processing_time_ms: 100,
            };
            cache.insert(key, result);
        }
        assert_eq!(cache.len(), 3);
        // First 2 entries should be evicted
        assert!(cache.get(&BubbleCacheKey::new(0, "hash0", "ocr")).is_none());
        assert!(cache.get(&BubbleCacheKey::new(3, "hash3", "ocr")).is_some());
    }

    #[test]
    fn test_cache_invalidate() {
        let mut cache = BubbleCache::new(10);
        for i in 0..5 {
            let key = BubbleCacheKey::new(1, &format!("hash{}", i), "ocr");
            let result = BubblePageResult {
                page_id: 1,
                page_hash: format!("hash{}", i),
                ocr_hash: "ocr".to_string(),
                bubbles: vec![],
                matches: vec![],
                engine_version: "1.0".to_string(),
                processing_time_ms: 100,
            };
            cache.insert(key, result);
        }
        cache.invalidate(1);
        assert_eq!(cache.len(), 0);
    }
}
