use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum FlatpakScope {
    User,
    System,
}

#[cfg(target_os = "linux")]
pub fn detect_scope() -> Option<FlatpakScope> {
    let info = std::fs::read_to_string("/.flatpak-info").ok()?;
    scope_from_info(&info)
}

#[cfg(not(target_os = "linux"))]
pub fn detect_scope() -> Option<FlatpakScope> {
    None
}

#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
pub(crate) fn scope_from_info(info: &str) -> Option<FlatpakScope> {
    let mut in_instance = false;
    for line in info.lines().map(str::trim) {
        if line.starts_with('[') {
            in_instance = line == "[Instance]";
            continue;
        }
        if !in_instance {
            continue;
        }
        if let Some(path) = line.strip_prefix("app-path=") {
            return Some(if path.contains("/.local/share/flatpak/") {
                FlatpakScope::User
            } else {
                FlatpakScope::System
            });
        }
    }
    None
}
