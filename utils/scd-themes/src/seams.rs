use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use futures_util::future::BoxFuture;
use sc_net::{FetchRequest, Head, Net};

pub const DEFAULT_THEMES_RAW_BASE: &str =
    "https://raw.githubusercontent.com/zxcloli666/SoundCloud-Desktop";
const MIRROR_TIMEOUT: Duration = Duration::from_secs(20);
const DIRECT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    Http(u16),
    TooLarge,
    Network(String),
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(status) => write!(f, "HTTP {status}"),
            Self::TooLarge => f.write_str("response too large"),
            Self::Network(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for FetchError {}

pub struct NetFetcher {
    net: Net,
    raw_base: String,
    next_id: AtomicU32,
}

impl NetFetcher {
    pub fn new(net: Net, raw_base: impl Into<String>) -> Self {
        Self {
            net,
            raw_base: raw_base.into().trim_end_matches('/').to_owned(),
            next_id: AtomicU32::new(1),
        }
    }

    pub fn mirror_url(&self, url: &str) -> Option<String> {
        if self.raw_base.is_empty() {
            return None;
        }
        let under_base = url == self.raw_base
            || url
                .strip_prefix(&self.raw_base)
                .is_some_and(|rest| rest.starts_with('/'));
        if !under_base {
            return None;
        }
        let upstream = self.net.images().upstream().trim_end_matches('/');
        if upstream.is_empty() {
            return None;
        }
        Some(format!(
            "{upstream}/x-target/{}",
            BASE64.encode(url.as_bytes())
        ))
    }

    pub async fn fetch(&self, url: &str, max_bytes: usize) -> Result<Vec<u8>, FetchError> {
        if let Some(mirrored) = self.mirror_url(url) {
            let mirror_id = self.next_id.fetch_add(1, Ordering::Relaxed);
            if let Ok(bytes) = Self::fetch_one(
                self.net.clone(),
                mirror_id,
                mirrored,
                max_bytes,
                MIRROR_TIMEOUT,
            )
            .await
            {
                return Ok(bytes);
            }
        }
        let direct_id = self.next_id.fetch_add(1, Ordering::Relaxed);
        Self::fetch_one(
            self.net.clone(),
            direct_id,
            url.to_owned(),
            max_bytes,
            DIRECT_TIMEOUT,
        )
        .await
    }

    async fn fetch_one(
        net: Net,
        id: u32,
        url: String,
        max_bytes: usize,
        timeout: Duration,
    ) -> Result<Vec<u8>, FetchError> {
        let request = FetchRequest {
            id,
            url,
            method: "GET".to_owned(),
            headers: Vec::new(),
            body: None,
            timeout_ms: Some(timeout.as_millis() as u64),
            route: None,
            long_poll: false,
            trace: None,
        };
        let response = net.fetch(request).await;
        match response.head {
            Head::Answer {
                status, headers, ..
            } => {
                if !(200..300).contains(&status) {
                    return Err(FetchError::Http(status));
                }
                let advertised = headers
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                    .and_then(|(_, value)| value.trim().parse::<usize>().ok());
                if advertised.is_some_and(|len| len > max_bytes) || response.body.len() > max_bytes
                {
                    return Err(FetchError::TooLarge);
                }
                Ok(response.body)
            }
            Head::Failed { error } => Err(FetchError::Network(error.message)),
        }
    }
}

pub trait Clock: Send + Sync {
    fn now_unix_ms(&self) -> u64;
    fn now_mono_ms(&self) -> u64;
    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()>;
}

pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_unix_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64)
    }

    fn now_mono_ms(&self) -> u64 {
        self.origin.elapsed().as_millis() as u64
    }

    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        Box::pin(tokio::time::sleep(duration))
    }
}
