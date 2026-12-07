mod konachan;
mod pinterest;
mod safebooru;
mod wallhaven;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use sc_net::wreq::header::{ACCEPT, HeaderMap, HeaderName, HeaderValue, USER_AGENT};
use sc_net::{IMAGE_ROUTE, Net};
use serde_json::Value;

use crate::error::WallpaperError;
use crate::types::{WallpaperHit, WallpaperSearchQuery, WallpaperSource};

const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36";
pub(crate) const BOORU_LIMIT: usize = 24;

pub struct SearchPage {
    pub items: Vec<WallpaperHit>,
    pub cursor: Option<String>,
}

pub struct RelayClient {
    net: Net,
}

impl RelayClient {
    pub fn new(net: Net) -> Self {
        Self { net }
    }

    pub async fn search(
        &self,
        query: &WallpaperSearchQuery,
        cursor: Option<&str>,
        api_key: Option<&str>,
    ) -> Result<SearchPage, WallpaperError> {
        match query.source {
            WallpaperSource::Wallhaven => wallhaven::search(self, query, cursor, api_key).await,
            WallpaperSource::Konachan => konachan::search(self, query, cursor).await,
            WallpaperSource::Safebooru => safebooru::search(self, query, cursor).await,
            WallpaperSource::Pinterest => pinterest::search(self, query, cursor).await,
        }
    }

    pub async fn download(&self, raw_url: &str) -> Result<Vec<u8>, WallpaperError> {
        let parsed = url::Url::parse(raw_url.trim()).map_err(|_| WallpaperError::InvalidUrl)?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(WallpaperError::InvalidUrl);
        }
        self.get_bytes(parsed.as_str(), "image/*,*/*;q=0.8", &[])
            .await
    }

    pub(crate) fn make_hit(
        &self,
        id: String,
        thumb: String,
        full: String,
        resolution: String,
    ) -> WallpaperHit {
        let thumb_url = proxied_thumb_url(&thumb, self.net.images().upstream());
        WallpaperHit {
            id,
            thumb,
            thumb_url,
            full,
            resolution,
        }
    }

    pub(crate) async fn get_json(
        &self,
        base: &str,
        params: &[(&str, String)],
        extra: &[(&'static str, &'static str)],
    ) -> Result<Value, WallpaperError> {
        let url =
            url::Url::parse_with_params(base, params).map_err(|_| WallpaperError::InvalidUrl)?;
        let body = self
            .get_bytes(url.as_str(), "application/json", extra)
            .await?;
        if body.iter().all(u8::is_ascii_whitespace) {
            return Ok(Value::Array(Vec::new()));
        }
        serde_json::from_slice(&body)
            .map_err(|error| WallpaperError::BadResponse(error.to_string()))
    }

    async fn get_bytes(
        &self,
        target_url: &str,
        accept: &'static str,
        extra: &[(&'static str, &'static str)],
    ) -> Result<Vec<u8>, WallpaperError> {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_static(BROWSER_UA));
        headers.insert(ACCEPT, HeaderValue::from_static(accept));
        for &(name, value) in extra {
            headers.insert(
                HeaderName::from_static(name),
                HeaderValue::from_static(value),
            );
        }
        let (status, body) = self.net.relayed_image(target_url, &headers).await;
        match status {
            200..=299 => Ok(body),
            401 => Err(WallpaperError::Unauthorized),
            429 => Err(WallpaperError::RateLimited),
            _ => Err(WallpaperError::Network(format!("http {status}"))),
        }
    }
}

pub fn proxied_thumb_url(thumb: &str, upstream: &str) -> String {
    let target_upstream = if upstream.starts_with("https://images.") {
        upstream
    } else {
        sc_net::image_cache::DEFAULT_UPSTREAM
    };
    let payload = serde_json::to_string(&[thumb, target_upstream]).unwrap_or_default();
    let encoded = BASE64.encode(payload.as_bytes());
    let escaped = utf8_percent_encode(&encoded, NON_ALPHANUMERIC);
    format!("/m/{IMAGE_ROUTE}/{escaped}")
}

pub(crate) fn field(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}

pub(crate) fn first_nonempty(opts: &[String]) -> String {
    opts.iter()
        .find(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default()
}

pub(crate) fn id_of(v: &Value, fallback: &str) -> String {
    match v.get("id") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => fallback.to_owned(),
    }
}

pub(crate) fn dims(v: &Value) -> String {
    let w = v.get("width").and_then(Value::as_u64).unwrap_or(0);
    let h = v.get("height").and_then(Value::as_u64).unwrap_or(0);
    if w > 0 && h > 0 {
        format!("{w}x{h}")
    } else {
        String::new()
    }
}

pub(crate) fn page_from_cursor(cursor: Option<&str>) -> u32 {
    cursor
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|&n| n >= 1)
        .unwrap_or(1)
}

pub(crate) fn next_booru_cursor(count: usize, page: u32) -> Option<String> {
    (count >= BOORU_LIMIT).then(|| (page + 1).to_string())
}

pub(crate) fn tags_from_query(query: &str) -> Vec<String> {
    query.split_whitespace().map(str::to_owned).collect()
}
