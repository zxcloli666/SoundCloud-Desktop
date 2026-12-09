#![cfg(target_os = "windows")]

use http::Uri;
use sc_net::SystemProxy;
use scd_netprobe::OsSystemProxy;
use windows_registry::CURRENT_USER;

const INTERNET_SETTINGS: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

#[test]
#[ignore = "real OS session, CI step Real OS session"]
fn windows_system_proxy_reads_hkcu_internet_settings_and_respects_overrides() {
    clear_proxy_env();
    let _restore = InternetSettingsRestore::capture();

    let key = CURRENT_USER.create(INTERNET_SETTINGS).unwrap();
    key.set_u32("ProxyEnable", 1).unwrap();
    key.set_string("ProxyServer", "127.0.0.1:8899").unwrap();
    key.set_string("ProxyOverride", "localhost;*.local")
        .unwrap();

    let proxy = OsSystemProxy::new();
    let remote: Uri = "https://api-v2.soundcloud.com/tracks".parse().unwrap();
    let local: Uri = "http://localhost/health".parse().unwrap();
    assert!(proxy.is_proxied("https://api-v2.soundcloud.com/tracks"));
    assert!(proxy.proxy_for(&remote).is_some());
    assert!(!proxy.is_proxied("http://localhost/health"));
    assert!(proxy.proxy_for(&local).is_some());

    key.set_u32("ProxyEnable", 0).unwrap();
    let disabled = OsSystemProxy::new();
    assert!(!disabled.is_proxied("https://api-v2.soundcloud.com/tracks"));
    assert!(disabled.proxy_for(&remote).is_none());
}

fn clear_proxy_env() {
    for name in [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "NO_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
        "no_proxy",
    ] {
        unsafe {
            std::env::remove_var(name);
        }
    }
}

struct InternetSettingsRestore {
    enable: Option<u32>,
    server: Option<String>,
    overrides: Option<String>,
}

impl InternetSettingsRestore {
    fn capture() -> Self {
        let key = CURRENT_USER.open(INTERNET_SETTINGS).ok();
        Self {
            enable: key.as_ref().and_then(|k| k.get_u32("ProxyEnable").ok()),
            server: key.as_ref().and_then(|k| k.get_string("ProxyServer").ok()),
            overrides: key
                .as_ref()
                .and_then(|k| k.get_string("ProxyOverride").ok()),
        }
    }
}

impl Drop for InternetSettingsRestore {
    fn drop(&mut self) {
        let Ok(key) = CURRENT_USER
            .options()
            .read()
            .write()
            .open(INTERNET_SETTINGS)
        else {
            return;
        };
        match self.enable {
            Some(v) => {
                let _ = key.set_u32("ProxyEnable", v);
            }
            None => {
                let _ = key.remove_value("ProxyEnable");
            }
        }
        match &self.server {
            Some(v) => {
                let _ = key.set_string("ProxyServer", v);
            }
            None => {
                let _ = key.remove_value("ProxyServer");
            }
        }
        match &self.overrides {
            Some(v) => {
                let _ = key.set_string("ProxyOverride", v);
            }
            None => {
                let _ = key.remove_value("ProxyOverride");
            }
        }
    }
}
