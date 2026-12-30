use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use sc_net::{Net, RawFetcher};
use serde_json::Value;

use super::types::{PromoIndex, PromoListResponse};

pub const DEFAULT_RAW_BASE: &str =
    "https://raw.githubusercontent.com/zxcloli666/SoundCloud-Desktop";
pub const DEFAULT_INDEX_PATH: &str = "refs/heads/promos-dist/v1/index.json";
const MAX_INDEX_BYTES: usize = 512 * 1024;
const CACHE_TTL: Duration = Duration::from_secs(15 * 60);
const DISK_CACHE_NAME: &str = "promos-index.json";
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct CacheEntry {
    campaigns: Vec<Value>,
    fetched_at: Option<Instant>,
}

#[derive(Clone)]
pub struct PromoFetcher {
    fetcher: RawFetcher,
    index_url: String,
    cache_path: PathBuf,
    ttl: Duration,
    mem: Arc<Mutex<CacheEntry>>,
    refresh_lock: Arc<tokio::sync::Mutex<()>>,
}

impl PromoFetcher {
    pub fn new(net: Net, cache_dir: &Path) -> Self {
        Self::with_endpoint(net, DEFAULT_RAW_BASE, DEFAULT_INDEX_PATH, cache_dir)
    }

    pub fn with_endpoint(net: Net, raw_base: &str, index_path: &str, cache_dir: &Path) -> Self {
        let base = raw_base.trim_end_matches('/');
        let path = index_path.trim_start_matches('/');
        let index_url = format!("{base}/{path}");
        let fetcher = RawFetcher::new(net, base);
        let cache_path = cache_dir.join(DISK_CACHE_NAME);
        let initial = read_disk_cache(&cache_path).unwrap_or_default();
        Self {
            fetcher,
            index_url,
            cache_path,
            ttl: CACHE_TTL,
            mem: Arc::new(Mutex::new(CacheEntry {
                campaigns: initial,
                fetched_at: None,
            })),
            refresh_lock: Arc::new(tokio::sync::Mutex::new(())),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_direct_url(
        net: Net,
        index_url: impl Into<String>,
        cache_dir: &Path,
        ttl: Duration,
    ) -> Self {
        let cache_path = cache_dir.join(DISK_CACHE_NAME);
        let initial = read_disk_cache(&cache_path).unwrap_or_default();
        Self {
            fetcher: RawFetcher::new(net, ""),
            index_url: index_url.into(),
            cache_path,
            ttl,
            mem: Arc::new(Mutex::new(CacheEntry {
                campaigns: initial,
                fetched_at: None,
            })),
            refresh_lock: Arc::new(tokio::sync::Mutex::new(())),
        }
    }

    pub async fn list(&self) -> PromoListResponse {
        if let Some(fresh) = self.read_fresh() {
            return PromoListResponse { campaigns: fresh };
        }
        let _guard = self.refresh_lock.lock().await;
        if let Some(fresh) = self.read_fresh() {
            return PromoListResponse { campaigns: fresh };
        }
        match self.fetch_remote().await {
            Some(campaigns) => {
                self.store_fresh(campaigns.clone());
                PromoListResponse { campaigns }
            }
            None => {
                let fallback = self.read_fallback();
                self.mark_attempted();
                PromoListResponse {
                    campaigns: fallback,
                }
            }
        }
    }

    fn read_fresh(&self) -> Option<Vec<Value>> {
        let guard = self.mem.lock().unwrap_or_else(PoisonError::into_inner);
        let at = guard.fetched_at?;
        (at.elapsed() < self.ttl).then(|| guard.campaigns.clone())
    }

    fn read_fallback(&self) -> Vec<Value> {
        let guard = self.mem.lock().unwrap_or_else(PoisonError::into_inner);
        if !guard.campaigns.is_empty() {
            return guard.campaigns.clone();
        }
        drop(guard);
        read_disk_cache(&self.cache_path).unwrap_or_default()
    }

    fn store_fresh(&self, campaigns: Vec<Value>) {
        write_disk_cache(&self.cache_path, &campaigns);
        let mut guard = self.mem.lock().unwrap_or_else(PoisonError::into_inner);
        guard.campaigns = campaigns;
        guard.fetched_at = Some(Instant::now());
    }

    fn mark_attempted(&self) {
        let mut guard = self.mem.lock().unwrap_or_else(PoisonError::into_inner);
        guard.fetched_at = Some(Instant::now());
    }

    async fn fetch_remote(&self) -> Option<Vec<Value>> {
        let bytes = self
            .fetcher
            .fetch(&self.index_url, MAX_INDEX_BYTES, None)
            .await
            .ok()?;
        parse_index_bytes(&bytes)
    }
}

fn parse_index_bytes(bytes: &[u8]) -> Option<Vec<Value>> {
    let index: PromoIndex = serde_json::from_slice(bytes).ok()?;
    if index.version != 1 {
        return None;
    }
    let campaigns = index
        .campaigns
        .into_iter()
        .filter(Value::is_object)
        .collect();
    Some(campaigns)
}

fn read_disk_cache(path: &Path) -> Option<Vec<Value>> {
    let bytes = std::fs::read(path).ok()?;
    parse_index_bytes(&bytes)
}

fn write_disk_cache(path: &Path, campaigns: &[Value]) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let payload = PromoIndex {
        version: 1,
        campaigns: campaigns.to_vec(),
    };
    let Ok(bytes) = serde_json::to_vec(&payload) else {
        return;
    };
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("json.{}.{seq}.tmp", std::process::id()));
    if std::fs::write(&tmp, bytes).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}
