use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

const BRIDGE_JS_TEMPLATE: &str = include_str!("../bridge.js");
const BRIDGE_EVENT_PLACEHOLDER: &str = "__BRIDGE_EVENT__";

static EVENT_COUNTER: AtomicU64 = AtomicU64::new(1);

pub(super) fn generate_event_name() -> String {
    let seq = EVENT_COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut h1 = RandomState::new().build_hasher();
    h1.write_u64(seq);
    let a = h1.finish();
    let mut h2 = RandomState::new().build_hasher();
    h2.write_u64(a ^ seq);
    let b = h2.finish();
    format!("scd-ms-{a:016x}{b:016x}")
}

pub(super) fn build_bridge_script(event_name: &str) -> String {
    BRIDGE_JS_TEMPLATE.replace(BRIDGE_EVENT_PLACEHOLDER, event_name)
}

#[cfg(target_os = "macos")]
pub(super) fn platform_user_agent() -> Option<String> {
    use std::process::Command;
    use std::sync::OnceLock;

    static UA: OnceLock<String> = OnceLock::new();
    let ua = UA.get_or_init(|| {
        let version = Command::new("/usr/bin/plutil")
            .args([
                "-extract",
                "CFBundleShortVersionString",
                "raw",
                "/Applications/Safari.app/Contents/Info.plist",
            ])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
            .unwrap_or_else(|| "18.4".to_owned());
        format!(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/{version} Safari/605.1.15"
        )
    });
    Some(ua.clone())
}

#[cfg(not(target_os = "macos"))]
pub(super) fn platform_user_agent() -> Option<String> {
    None
}
