use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};

use serde::{Deserialize, Serialize};

use super::provider::TranslationResponse;

/// Cache key for translation results.
/// Includes everything that could affect the output:
/// - page_hash: page image content
/// - bubble_hash: bubble detection results  
/// - source_text: the original text
/// - prompt_hash: which prompt template was used
/// - provider: which AI provider
/// - model: which model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationCacheKey {
    pub page_hash: String,
    pub source_text: String,
    pub prompt_hash: String,
    pub target_lang: String,
    pub provider: String,
    pub model: String,
}

impl TranslationCacheKey {
    pub fn new(
        page_hash: &str,
        source_text: &str,
        prompt: &str,
        target_lang: &str,
        provider: &str,
        model: &str,
    ) -> Self {
        Self {
            page_hash: page_hash.to_string(),
            source_text: source_text.to_string(),
            prompt_hash: Self::hash_string(prompt),
            target_lang: target_lang.to_string(),
            provider: provider.to_string(),
            model: model.to_string(),
        }
    }

    fn hash_string(s: &str) -> String {
        use blake3::Hasher;
        let mut hasher = Hasher::new();
        hasher.update(s.as_bytes());
        hasher.finalize().to_string()
    }
}

impl Hash for TranslationCacheKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.page_hash.hash(state);
        self.source_text.hash(state);
        self.prompt_hash.hash(state);
        self.target_lang.hash(state);
        self.provider.hash(state);
        self.model.hash(state);
    }
}

impl PartialEq for TranslationCacheKey {
    fn eq(&self, other: &Self) -> bool {
        self.page_hash == other.page_hash
            && self.source_text == other.source_text
            && self.prompt_hash == other.prompt_hash
            && self.target_lang == other.target_lang
            && self.provider == other.provider
            && self.model == other.model
    }
}

impl Eq for TranslationCacheKey {}

/// Cached translation entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedTranslation {
    pub key: TranslationCacheKey,
    pub response: TranslationResponse,
    pub cached_at: String,
    pub hit_count: u32,
}

/// In-memory translation cache with LRU eviction
pub struct TranslationCache {
    cache: HashMap<u64, CachedTranslation>,
    access_order: VecDeque<u64>,
    max_entries: usize,
    stats: CacheStats,
}

/// Cache statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub entries: usize,
    pub hit_rate: f64,
}

impl TranslationCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            cache: HashMap::new(),
            access_order: VecDeque::new(),
            max_entries,
            stats: CacheStats {
                hits: 0,
                misses: 0,
                entries: 0,
                hit_rate: 0.0,
            },
        }
    }

    /// Compute a hash for a cache key to use as a lookup key
    fn compute_key_hash(key: &TranslationCacheKey) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        hasher.finish()
    }

    /// Look up a translation in the cache.
    pub fn get(&mut self, key: &TranslationCacheKey) -> Option<&TranslationResponse> {
        let key_hash = Self::compute_key_hash(key);

        if let Some(entry) = self.cache.get_mut(&key_hash) {
            entry.hit_count += 1;
            self.stats.hits += 1;
            self.stats.hit_rate =
                self.stats.hits as f64 / (self.stats.hits + self.stats.misses).max(1) as f64;

            // Move to front of access order
            if let Some(pos) = self.access_order.iter().position(|k| *k == key_hash) {
                let k = self.access_order.remove(pos).unwrap();
                self.access_order.push_back(k);
            }

            Some(&entry.response)
        } else {
            self.stats.misses += 1;
            self.stats.hit_rate =
                self.stats.hits as f64 / (self.stats.hits + self.stats.misses).max(1) as f64;
            None
        }
    }

    /// Insert a translation into the cache.
    pub fn insert(&mut self, key: TranslationCacheKey, response: TranslationResponse) {
        let key_hash = Self::compute_key_hash(&key);

        // Evict oldest if at capacity
        if self.cache.len() >= self.max_entries {
            if let Some(oldest) = self.access_order.pop_front() {
                self.cache.remove(&oldest);
            }
        }

        let entry = CachedTranslation {
            key,
            response,
            cached_at: chrono_now(),
            hit_count: 0,
        };

        self.access_order.push_back(key_hash);
        self.cache.insert(key_hash, entry);
        self.stats.entries = self.cache.len();
    }

    /// Invalidate cache for a specific page
    pub fn invalidate_page(&mut self, page_hash: &str) {
        let keys_to_remove: Vec<u64> = self
            .cache
            .iter()
            .filter(|(_, entry)| entry.key.page_hash == page_hash)
            .map(|(k, _)| *k)
            .collect();

        for key in keys_to_remove {
            self.cache.remove(&key);
            self.access_order.retain(|k| *k != key);
        }

        self.stats.entries = self.cache.len();
    }

    /// Clear all cached translations
    pub fn clear(&mut self) {
        self.cache.clear();
        self.access_order.clear();
        self.stats.entries = 0;
    }

    /// Get cache statistics
    pub fn stats(&self) -> &CacheStats {
        &self.stats
    }

    /// Number of entries
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// Returns true if the cache is empty
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }
}

fn chrono_now() -> String {
    // Simple timestamp without chrono dependency
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("ts:{}", now.as_secs())
}

impl Default for TranslationCache {
    fn default() -> Self {
        Self::new(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_key(text: &str) -> TranslationCacheKey {
        TranslationCacheKey::new("page1", text, "prompt1", "en", "mock", "v1")
    }

    fn make_response(text: &str) -> TranslationResponse {
        TranslationResponse {
            translated_text: text.to_string(),
            provider: "mock".to_string(),
            model: "v1".to_string(),
            confidence: Some(0.9),
            usage: None,
        }
    }

    #[test]
    fn test_cache_insert_and_hit() {
        let mut cache = TranslationCache::new(10);
        let key = make_key("hello");
        cache.insert(key.clone(), make_response("こんにちは"));

        let result = cache.get(&key);
        assert!(result.is_some());
        assert_eq!(result.unwrap().translated_text, "こんにちは");
        assert_eq!(cache.stats().hits, 1);
    }

    #[test]
    fn test_cache_miss() {
        let mut cache = TranslationCache::new(10);
        let key = make_key("hello");
        let result = cache.get(&key);
        assert!(result.is_none());
        assert_eq!(cache.stats().misses, 1);
    }

    #[test]
    fn test_cache_eviction() {
        let mut cache = TranslationCache::new(3);
        for i in 0..5 {
            let key = make_key(&format!("text{}", i));
            cache.insert(key, make_response(&format!("trans{}", i)));
        }
        assert_eq!(cache.len(), 3);

        // Oldest entries should be evicted
        assert!(cache.get(&make_key("text0")).is_none());
        assert!(cache.get(&make_key("text3")).is_some());
    }

    #[test]
    fn test_cache_invalidate_page() {
        let mut cache = TranslationCache::new(10);
        let key1 = TranslationCacheKey::new("page1", "hello", "prompt", "en", "mock", "v1");
        let key2 = TranslationCacheKey::new("page1", "world", "prompt", "en", "mock", "v1");
        let key3 = TranslationCacheKey::new("page2", "test", "prompt", "en", "mock", "v1");

        cache.insert(key1, make_response("こんにちは"));
        cache.insert(key2, make_response("世界"));
        cache.insert(key3, make_response("テスト"));

        cache.invalidate_page("page1");
        assert_eq!(cache.len(), 1);
    }
}
