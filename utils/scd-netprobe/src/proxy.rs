use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use http::Uri;
use hyper_util::client::proxy::matcher::Matcher;
use sc_net::{SystemProxy, wreq};
use sc_netcheck::probe::env_proxy_names;

use crate::registry::registry_proxy;
use crate::snapshot::{Snapshot, read_system};

const REREAD: Duration = Duration::from_secs(3);

type Reader = Arc<dyn Fn() -> Snapshot + Send + Sync>;

struct RefreshGuard(Arc<AtomicBool>);

impl Drop for RefreshGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub struct OsSystemProxy {
    read: Reader,
    reread: Duration,
    snapshot: Arc<RwLock<Arc<Snapshot>>>,
    refreshing: Arc<AtomicBool>,
}

impl OsSystemProxy {
    pub fn new() -> Self {
        Self::with_reader(read_system, REREAD)
    }

    fn with_reader(read: impl Fn() -> Snapshot + Send + Sync + 'static, reread: Duration) -> Self {
        let initial = Arc::new(read());
        Self {
            read: Arc::new(read),
            reread,
            snapshot: Arc::new(RwLock::new(initial)),
            refreshing: Arc::new(AtomicBool::new(false)),
        }
    }

    fn current(&self) -> Arc<Snapshot> {
        let current = Arc::clone(
            &self
                .snapshot
                .read()
                .unwrap_or_else(|poison| poison.into_inner()),
        );
        if current.read_at.elapsed() < self.reread {
            return current;
        }
        if self.reread.is_zero() {
            let next = Arc::new((self.read)());
            let mut guard = self
                .snapshot
                .write()
                .unwrap_or_else(|poison| poison.into_inner());
            *guard = Arc::clone(&next);
            return next;
        }
        if self
            .refreshing
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            let read = Arc::clone(&self.read);
            let snapshot = Arc::clone(&self.snapshot);
            let refreshing = Arc::clone(&self.refreshing);
            let refresh = move || {
                let _guard = RefreshGuard(refreshing);
                let next = Arc::new(read());
                let mut guard = snapshot
                    .write()
                    .unwrap_or_else(|poison| poison.into_inner());
                *guard = next;
            };
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                handle.spawn_blocking(refresh);
            } else {
                std::thread::spawn(refresh);
            }
        }
        current
    }
}

impl Default for OsSystemProxy {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemProxy for OsSystemProxy {
    fn proxy_for(&self, uri: &Uri) -> Option<wreq::Proxy> {
        let snapshot = self.current();
        match &snapshot.registry {
            Some(registry) => registry_proxy(&registry.server, &registry.overrides, uri),
            None => first_hop(&snapshot.matcher, uri),
        }
    }

    fn env_proxy_set(&self) -> bool {
        !env_proxy_names().is_empty()
    }

    fn is_proxied(&self, url: &str) -> bool {
        let Ok(uri) = url.parse::<Uri>() else {
            return false;
        };
        intercept(&self.current().matcher, &uri).is_some()
    }
}

fn first_hop(matcher: &Matcher, dst: &Uri) -> Option<wreq::Proxy> {
    intercept(matcher, dst).and_then(|url| wreq::Proxy::all(url).ok())
}

pub(crate) fn intercept(matcher: &Matcher, dst: &Uri) -> Option<String> {
    matcher.intercept(dst).map(|proxy| proxy.uri().to_string())
}

#[cfg(test)]
#[path = "proxy_tests.rs"]
mod tests;
