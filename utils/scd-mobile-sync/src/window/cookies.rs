use std::sync::{Arc, Mutex};

use wry::WebView;
use wry::cookie::Cookie;

use super::port::WindowShared;
use crate::guard;

pub(super) fn flush_pending_cookies(webview: &WebView, shared: &Arc<Mutex<WindowShared>>) {
    let cookies = shared
        .lock()
        .map(|mut s| std::mem::take(&mut s.pending_cookies))
        .unwrap_or_default();
    if cookies.is_empty() {
        return;
    }
    let existing = webview.cookies().unwrap_or_default();
    for cookie in cookies {
        let name = cookie.name().to_owned();
        let domain = cookie.domain().unwrap_or("").to_owned();
        for old in &existing {
            if old.name() == name && cookie_domain_applies_to_host(old.domain(), &domain) {
                let _ = webview.delete_cookie(old);
            }
        }
        match webview.set_cookie(&cookie) {
            Ok(()) => {
                if let Ok(state) = shared.lock() {
                    state.emit_trace(&format!("cookie applied name={name} domain={domain}"));
                }
            }
            Err(error) => {
                tracing::warn!(
                    name = %name,
                    domain = %domain,
                    error = %error,
                    "failed to apply webview cookie"
                );
                if let Ok(state) = shared.lock() {
                    state.emit_trace(&format!(
                        "cookie ERROR name={name} domain={domain} err={error}"
                    ));
                }
            }
        }
    }
}

pub(super) fn parse_allowed_cookie(
    raw: &str,
    override_domain: Option<&str>,
    allowed_hosts: &[String],
) -> Result<Cookie<'static>, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 8192 {
        return Err("empty_or_too_long");
    }
    if trimmed.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0) {
        return Err("bad_chars");
    }
    let mut cookie = Cookie::parse(trimmed.to_owned()).map_err(|_| "invalid_cookie")?;
    if cookie.name().trim().is_empty() || cookie.value().trim().is_empty() {
        return Err("empty_cookie");
    }
    if cookie
        .max_age()
        .is_some_and(|duration| duration.whole_seconds() <= 0)
    {
        return Err("expired_cookie");
    }
    let candidate = override_domain
        .or_else(|| cookie.domain())
        .map(|d| d.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|d| !d.is_empty())
        .ok_or("missing_cookie_domain")?;
    if !guard::valid_host(&candidate) || !guard::host_matches_list(&candidate, allowed_hosts) {
        return Err("foreign_cookie_domain");
    }
    cookie.set_domain(candidate);
    if cookie.path().is_none_or(|p| p.is_empty()) {
        cookie.set_path("/");
    }
    cookie.set_secure(true);
    Ok(cookie)
}

pub(super) fn cookie_domain_applies_to_host(
    existing_domain: Option<&str>,
    target_host: &str,
) -> bool {
    let Some(existing) = existing_domain else {
        return false;
    };
    let domain = existing.trim().trim_start_matches('.').to_ascii_lowercase();
    let target = target_host
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    if domain.is_empty() || target.is_empty() {
        return false;
    }
    target == domain || target.ends_with(&format!(".{domain}"))
}
