use std::sync::{Arc, Mutex, PoisonError};

use bytes::Bytes;
use futures_util::future::BoxFuture;
use sc_net::Net;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    pub content_type: String,
    pub data: Bytes,
}

pub trait Covers: Send + Sync + 'static {
    fn fetch(&self, url: &str) -> BoxFuture<'static, Option<Cover>>;
}

pub(crate) struct NetCovers(pub Net);

impl Covers for NetCovers {
    fn fetch(&self, url: &str) -> BoxFuture<'static, Option<Cover>> {
        let net = self.0.clone();
        let url = url.to_owned();
        Box::pin(async move {
            let image = net.fetch_image(&url).await;
            let found = image.status == 200 && image.content_type.starts_with("image/");
            found.then(|| Cover {
                content_type: image.content_type,
                data: Bytes::from(image.data),
            })
        })
    }
}

pub(crate) struct CoverCache {
    source: Arc<dyn Covers>,
    held: Mutex<Option<(String, Arc<Cover>)>>,
}

impl CoverCache {
    pub(crate) fn new(source: Arc<dyn Covers>) -> Self {
        Self {
            source,
            held: Mutex::new(None),
        }
    }

    pub(crate) fn release_unless(&self, artwork: Option<&str>) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if held.as_ref().map(|(url, _)| url.as_str()) != artwork {
            *held = None;
        }
    }

    pub(crate) async fn load(
        &self,
        url: &str,
        still_current: impl Fn() -> bool,
    ) -> Option<Arc<Cover>> {
        if let Some(cover) = self.held_for(url) {
            return Some(cover);
        }
        let cover = Arc::new(self.source.fetch(url).await?);
        if still_current() {
            let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
            *held = Some((url.to_owned(), cover.clone()));
        }
        Some(cover)
    }

    fn held_for(&self, url: &str) -> Option<Arc<Cover>> {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let (held_url, cover) = held.as_ref()?;
        (held_url == url).then(|| cover.clone())
    }
}
