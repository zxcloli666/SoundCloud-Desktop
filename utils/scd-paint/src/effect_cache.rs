use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

use lru::LruCache;
use tiny_skia::Pixmap;

use crate::scene::LayerId;

pub const DEFAULT_IMAGE_SCALED_BYTES: usize = 16 * 1024 * 1024;
pub const DEFAULT_SVG_RASTER_BYTES: usize = 8 * 1024 * 1024;
pub const DEFAULT_SHADOW_BYTES: usize = 16 * 1024 * 1024;
pub const DEFAULT_LAYER_BLUR_BYTES: usize = 16 * 1024 * 1024;
pub const DEFAULT_BACKDROP_BLUR_BYTES: usize = 16 * 1024 * 1024;
pub const DEFAULT_SUBTREE_BYTES: usize = 16 * 1024 * 1024;
pub const DEFAULT_TEXT_BITMAP_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheLimits {
    pub image_scaled_bytes: usize,
    pub svg_raster_bytes: usize,
    pub shadow_bytes: usize,
    pub layer_blur_bytes: usize,
    pub backdrop_blur_bytes: usize,
    pub subtree_bytes: usize,
    pub text_bitmap_bytes: usize,
}

impl Default for CacheLimits {
    fn default() -> Self {
        Self {
            image_scaled_bytes: DEFAULT_IMAGE_SCALED_BYTES,
            svg_raster_bytes: DEFAULT_SVG_RASTER_BYTES,
            shadow_bytes: DEFAULT_SHADOW_BYTES,
            layer_blur_bytes: DEFAULT_LAYER_BLUR_BYTES,
            backdrop_blur_bytes: DEFAULT_BACKDROP_BLUR_BYTES,
            subtree_bytes: DEFAULT_SUBTREE_BYTES,
            text_bitmap_bytes: DEFAULT_TEXT_BITMAP_BYTES,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CacheBucketStats {
    pub used_bytes: usize,
    pub max_bytes: usize,
    pub entries: usize,
    pub hits: u64,
    pub misses: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CacheStats {
    pub image_scaled: CacheBucketStats,
    pub svg_raster: CacheBucketStats,
    pub shadows: CacheBucketStats,
    pub layer_blurs: CacheBucketStats,
    pub backdrop_blurs: CacheBucketStats,
    pub subtrees: CacheBucketStats,
    pub text_bitmaps: CacheBucketStats,
}

impl CacheStats {
    pub fn total_used_bytes(&self) -> usize {
        self.image_scaled.used_bytes
            + self.svg_raster.used_bytes
            + self.shadows.used_bytes
            + self.layer_blurs.used_bytes
            + self.backdrop_blurs.used_bytes
            + self.subtrees.used_bytes
            + self.text_bitmaps.used_bytes
    }

    pub fn total_max_bytes(&self) -> usize {
        self.image_scaled.max_bytes
            + self.svg_raster.max_bytes
            + self.shadows.max_bytes
            + self.layer_blurs.max_bytes
            + self.backdrop_blurs.max_bytes
            + self.subtrees.max_bytes
            + self.text_bitmaps.max_bytes
    }
}

pub(crate) struct ByteLru<K: Hash + Eq, V> {
    lru: LruCache<K, (V, usize)>,
    used_bytes: usize,
    max_bytes: usize,
    hits: u64,
    misses: u64,
}

impl<K: Hash + Eq, V> ByteLru<K, V> {
    pub(crate) fn new(max_bytes: usize) -> Self {
        Self {
            lru: LruCache::unbounded(),
            used_bytes: 0,
            max_bytes,
            hits: 0,
            misses: 0,
        }
    }

    pub(crate) fn get(&mut self, key: &K) -> Option<&V> {
        if let Some((val, _)) = self.lru.get(key) {
            self.hits = self.hits.saturating_add(1);
            Some(val)
        } else {
            self.misses = self.misses.saturating_add(1);
            None
        }
    }

    pub(crate) fn insert(&mut self, key: K, val: V, bytes: usize) {
        if bytes == 0 || bytes > self.max_bytes {
            return;
        }
        if let Some((_, old_bytes)) = self.lru.pop(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(old_bytes);
        }
        while self.used_bytes.saturating_add(bytes) > self.max_bytes {
            let Some((_, (_, evicted))) = self.lru.pop_lru() else {
                break;
            };
            self.used_bytes = self.used_bytes.saturating_sub(evicted);
        }
        self.lru.put(key, (val, bytes));
        self.used_bytes = self.used_bytes.saturating_add(bytes);
    }

    pub(crate) fn clear(&mut self) {
        self.lru.clear();
        self.used_bytes = 0;
    }

    pub(crate) fn stats(&self) -> CacheBucketStats {
        CacheBucketStats {
            used_bytes: self.used_bytes,
            max_bytes: self.max_bytes,
            entries: self.lru.len(),
            hits: self.hits,
            misses: self.misses,
        }
    }
}

#[derive(Clone)]
pub(crate) struct CachedTile {
    pub pixmap: Arc<Pixmap>,
    pub ox: i32,
    pub oy: i32,
}

pub(crate) struct EffectCache {
    pub shadows: ByteLru<u64, CachedTile>,
    pub layer_blurs: ByteLru<u64, CachedTile>,
    pub backdrop_blurs: ByteLru<u64, CachedTile>,
    pub subtrees: ByteLru<u64, CachedTile>,
    stable_groups: HashMap<LayerId, (u64, u8)>,
}

impl EffectCache {
    pub(crate) fn new(limits: CacheLimits) -> Self {
        Self {
            shadows: ByteLru::new(limits.shadow_bytes),
            layer_blurs: ByteLru::new(limits.layer_blur_bytes),
            backdrop_blurs: ByteLru::new(limits.backdrop_blur_bytes),
            subtrees: ByteLru::new(limits.subtree_bytes),
            stable_groups: HashMap::new(),
        }
    }

    pub(crate) fn record_group_stability(&mut self, id: &LayerId, hash: u64) -> bool {
        if let Some((prev_hash, count)) = self.stable_groups.get_mut(id) {
            if *prev_hash == hash {
                *count = count.saturating_add(1);
                return *count >= 2;
            }
            *prev_hash = hash;
            *count = 1;
            return false;
        }
        if self.stable_groups.len() >= 256 {
            self.stable_groups.clear();
        }
        self.stable_groups.insert(id.clone(), (hash, 1));
        false
    }

    pub(crate) fn clear(&mut self) {
        self.shadows.clear();
        self.layer_blurs.clear();
        self.backdrop_blurs.clear();
        self.subtrees.clear();
        self.stable_groups.clear();
    }
}

pub(crate) fn pixmap_bytes(pm: &Pixmap) -> usize {
    pm.data().len()
}
