use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use http::Uri;
use hyper_util::client::proxy::matcher::Matcher;
use sc_net::{SystemProxy, wreq};
use sc_netcheck::probe::env_proxy_names;

use crate::registry::registry_proxy;
use crate::snapshot::{Snapshot, read_system};

const REREAD: Duration = Duration::from_secs(3);

type Reader = Box<dyn Fn() -> Snapshot + Send + Sync>;

pub struct OsSystemProxy {
    read: Reader,
    reread: Duration,
    snapshot: Mutex<Snapshot>,
}

impl OsSystemProxy {
    pub fn new() -> Self {
        Self::with_reader(read_system, REREAD)
    }

    fn with_reader(read: impl Fn() -> Snapshot + Send + Sync + 'static, reread: Duration) -> Self {
        let snapshot = Mutex::new(read());
        Self {
            read: Box::new(read),
            reread,
            snapshot,
        }
    }

    fn fresh(&self) -> MutexGuard<'_, Snapshot> {
        let mut snapshot = self
            .snapshot
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if snapshot.read_at.elapsed() >= self.reread {
            *snapshot = (self.read)();
        }
        snapshot
    }
}

impl Default for OsSystemProxy {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemProxy for OsSystemProxy {
    fn proxy_for(&self, uri: &Uri) -> Option<wreq::Proxy> {
        let snapshot = self.fresh();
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
        intercept(&self.fresh().matcher, &uri).is_some()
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
