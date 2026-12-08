use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use image::imageops::FilterType;
use image::{GenericImageView, ImageFormat};
use sc_net::Net;
use scd_paint::ImageCache;
use tokio::runtime::Handle;

pub type LocalCoverFn = Arc<dyn Fn(&str) -> Option<PathBuf> + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CoverSource {
    Remote(String),
    LocalFile(PathBuf),
    LocalTrack(String),
}

struct ReadyCover {
    key: String,
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

pub struct CoverLoader {
    net: Option<Net>,
    local_cover: Option<LocalCoverFn>,
    runtime: Option<Handle>,
    capacity: usize,
    order: VecDeque<String>,
    loaded: HashSet<String>,
    failed: HashSet<String>,
    inflight: HashSet<String>,
    ready: Arc<Mutex<Vec<ReadyCover>>>,
}

impl Default for CoverLoader {
    fn default() -> Self {
        Self::new(None, None, None, 16)
    }
}

impl CoverLoader {
    pub fn new(
        net: Option<Net>,
        local_cover: Option<LocalCoverFn>,
        runtime: Option<Handle>,
        capacity: usize,
    ) -> Self {
        Self {
            net,
            local_cover,
            runtime,
            capacity: capacity.max(4),
            order: VecDeque::new(),
            loaded: HashSet::new(),
            failed: HashSet::new(),
            inflight: HashSet::new(),
            ready: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn drain_ready(&mut self, cache: &mut ImageCache) -> bool {
        let batch = {
            let mut guard = self.ready.lock().unwrap_or_else(|p| p.into_inner());
            std::mem::take(&mut *guard)
        };
        if batch.is_empty() {
            return false;
        }
        let mut changed = false;
        for item in batch {
            self.inflight.remove(&item.key);
            if item.rgba.is_empty() {
                self.failed.insert(item.key);
                continue;
            }
            if cache
                .insert_rgba(&item.key, item.width, item.height, item.rgba)
                .is_ok()
            {
                self.record_loaded(cache, item.key);
                changed = true;
            }
        }
        changed
    }

    pub fn ensure_cover(
        &mut self,
        cache: &mut ImageCache,
        source: &CoverSource,
        target_px: (u32, u32),
        on_ready: Arc<dyn Fn() + Send + Sync>,
    ) -> Option<String> {
        self.drain_ready(cache);
        let width = target_px.0.clamp(16, 512);
        let height = target_px.1.clamp(16, 512);
        let key = cover_cache_key(source, width, height);
        if self.loaded.contains(&key) && cache.key_revision(&key) != 0 {
            return Some(key);
        }
        if self.failed.contains(&key) || self.inflight.contains(&key) {
            return None;
        }
        let rt = self.runtime.clone()?;
        self.inflight.insert(key.clone());
        let net = self.net.clone();
        let local_cover = self.local_cover.clone();
        let ready = Arc::clone(&self.ready);
        let src = source.clone();
        rt.spawn(async move {
            let raw = fetch_cover_bytes(net, local_cover, &src).await;
            let decoded = raw
                .as_deref()
                .and_then(|bytes| decode_and_downscale_cover(bytes, width, height));
            let item = match decoded {
                Some((w, h, rgba)) => ReadyCover {
                    key,
                    width: w,
                    height: h,
                    rgba,
                },
                None => ReadyCover {
                    key,
                    width: 0,
                    height: 0,
                    rgba: Vec::new(),
                },
            };
            ready.lock().unwrap_or_else(|p| p.into_inner()).push(item);
            on_ready();
        });
        None
    }

    pub fn insert_static_cover(
        &mut self,
        cache: &mut ImageCache,
        key: impl Into<String>,
        bytes: &[u8],
        target_px: (u32, u32),
    ) -> Option<String> {
        let key = key.into();
        if let Some((w, h, rgba)) = decode_and_downscale_cover(bytes, target_px.0, target_px.1)
            && cache.insert_rgba(&key, w, h, rgba).is_ok()
        {
            self.record_loaded(cache, key.clone());
            return Some(key);
        }
        None
    }

    fn record_loaded(&mut self, cache: &mut ImageCache, key: String) {
        self.failed.remove(&key);
        if self.loaded.insert(key.clone()) {
            self.order.push_back(key);
            while self.order.len() > self.capacity {
                if let Some(old) = self.order.pop_front() {
                    self.loaded.remove(&old);
                    cache.remove(&old);
                }
            }
        }
    }
}

pub fn sized_cover_url(raw: &str, size: &str) -> String {
    let trimmed = raw.trim();
    let (base, query) = match trimmed.find('?') {
        Some(idx) => (&trimmed[..idx], &trimmed[idx..]),
        None => (trimmed, ""),
    };
    let lower = base.to_ascii_lowercase();
    for ext in [".jpg", ".jpeg", ".png", ".webp"] {
        let suffix = format!("-large{ext}");
        if lower.ends_with(&suffix) {
            let cut = base.len() - suffix.len();
            let orig_ext = &base[base.len() - ext.len()..];
            return format!("{}-{size}{orig_ext}{query}", &base[..cut]);
        }
    }
    trimmed.to_owned()
}

pub fn decode_and_downscale_cover(
    bytes: &[u8],
    target_w: u32,
    target_h: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    let format = image::guess_format(bytes).ok()?;
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP
    ) {
        return None;
    }
    let decoded = image::load_from_memory_with_format(bytes, format).ok()?;
    let (sw, sh) = decoded.dimensions();
    if sw == 0 || sh == 0 {
        return None;
    }
    let tw = target_w.max(1);
    let th = target_h.max(1);
    let resized = if sw == tw && sh == th {
        decoded.to_rgba8()
    } else {
        decoded
            .resize_to_fill(tw, th, FilterType::Lanczos3)
            .to_rgba8()
    };
    Some((resized.width(), resized.height(), resized.into_raw()))
}

fn cover_cache_key(source: &CoverSource, width: u32, height: u32) -> String {
    match source {
        CoverSource::Remote(url) => format!(
            "cover:r:{width}x{height}:{}",
            sized_cover_url(url, "t200x200")
        ),
        CoverSource::LocalFile(path) => format!("cover:f:{width}x{height}:{}", path.display()),
        CoverSource::LocalTrack(id) => format!("cover:l:{width}x{height}:{id}"),
    }
}

async fn fetch_cover_bytes(
    net: Option<Net>,
    local_cover: Option<LocalCoverFn>,
    source: &CoverSource,
) -> Option<Vec<u8>> {
    match source {
        CoverSource::Remote(url) => {
            let net = net?;
            let sized = sized_cover_url(url, "t200x200");
            let res = net.fetch_image(&sized).await;
            (res.status == 200 && !res.data.is_empty()).then_some(res.data)
        }
        CoverSource::LocalFile(path) => tokio::fs::read(path).await.ok(),
        CoverSource::LocalTrack(id) => {
            let path = local_cover.as_ref()?(id)?;
            tokio::fs::read(path).await.ok()
        }
    }
}
