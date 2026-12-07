use std::collections::HashMap;
use std::sync::Mutex;

pub(crate) const MAX_MATCHED_CACHE_BYTES: usize = 512 * 1024;

#[derive(Clone)]
pub(crate) struct WordMatch {
    pub words: Vec<(String, f64)>,
    pub idf: f64,
    pub best_sim: f64,
}

#[derive(Default)]
struct Inner {
    entries: HashMap<String, WordMatch>,
    bytes: usize,
}

#[derive(Default)]
pub(crate) struct WordMatchCache(Mutex<Inner>);

impl WordMatchCache {
    pub(crate) fn get(&self, token: &str) -> Option<WordMatch> {
        self.0.lock().ok()?.entries.get(token).cloned()
    }

    pub(crate) fn insert(&self, token: String, value: WordMatch) {
        let entry_bytes = estimate_bytes(&token, &value);
        if entry_bytes > MAX_MATCHED_CACHE_BYTES {
            return;
        }
        let Ok(mut guard) = self.0.lock() else {
            return;
        };
        if let Some(prev) = guard.entries.remove(&token) {
            guard.bytes = guard.bytes.saturating_sub(estimate_bytes(&token, &prev));
        }
        if guard.bytes.saturating_add(entry_bytes) > MAX_MATCHED_CACHE_BYTES {
            guard.entries.clear();
            guard.bytes = 0;
        }
        guard.entries.insert(token, value);
        guard.bytes = guard.bytes.saturating_add(entry_bytes);
    }
}

fn estimate_bytes(token: &str, value: &WordMatch) -> usize {
    let words_bytes: usize = value
        .words
        .iter()
        .map(|(w, _)| std::mem::size_of::<(String, f64)>() + w.len())
        .sum();
    std::mem::size_of::<(String, WordMatch)>() + token.len() + words_bytes
}

#[cfg(test)]
mod tests {
    use super::{MAX_MATCHED_CACHE_BYTES, WordMatch, WordMatchCache};

    #[test]
    fn word_match_cache_respects_byte_budget() {
        let cache = WordMatchCache::default();
        for i in 0..8000 {
            let token = format!("tok_{i:06}");
            let entry = WordMatch {
                words: vec![(format!("word_{i:06}_padding_payload"), 0.8)],
                idf: 1.0,
                best_sim: 0.8,
            };
            cache.insert(token, entry);
            let used = cache.0.lock().unwrap().bytes;
            assert!(used <= MAX_MATCHED_CACHE_BYTES);
        }
        let guard = cache.0.lock().unwrap();
        assert!(guard.bytes > 0);
        assert!(guard.bytes <= MAX_MATCHED_CACHE_BYTES);
        assert!(guard.entries.len() < 8000);
    }
}
