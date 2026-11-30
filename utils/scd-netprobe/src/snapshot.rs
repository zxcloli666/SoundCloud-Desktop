use std::time::Instant;

use hyper_util::client::proxy::matcher::Matcher;

pub struct Registry {
    pub server: String,
    pub overrides: String,
}

pub struct Snapshot {
    pub matcher: Matcher,
    pub registry: Option<Registry>,
    pub read_at: Instant,
}

impl Snapshot {
    pub fn new(matcher: Matcher, registry: Option<Registry>) -> Self {
        Self {
            matcher,
            registry,
            read_at: Instant::now(),
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn read_system() -> Snapshot {
    Snapshot::new(Matcher::from_system(), None)
}

#[cfg(target_os = "windows")]
pub fn read_system() -> Snapshot {
    use sc_netcheck::probe::env_proxy_names;

    use crate::registry::registry_matcher;

    let env_set = !env_proxy_names().is_empty();
    let registry = (!env_set).then(internet_settings).flatten();
    let matcher = match &registry {
        Some(found) => registry_matcher(&found.server, &found.overrides),
        None if env_set => Matcher::from_env(),
        None => Matcher::builder().build(),
    };
    Snapshot::new(matcher, registry)
}

#[cfg(target_os = "windows")]
fn internet_settings() -> Option<Registry> {
    let settings = windows_registry::CURRENT_USER
        .open("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings")
        .ok()?;
    if settings.get_u32("ProxyEnable").unwrap_or(0) == 0 {
        return None;
    }
    let server = settings.get_string("ProxyServer").ok()?;
    let overrides = settings.get_string("ProxyOverride").unwrap_or_default();
    Some(Registry { server, overrides })
}
