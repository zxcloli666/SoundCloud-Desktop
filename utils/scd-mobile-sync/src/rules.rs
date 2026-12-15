use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use url::Url;

use crate::guard::{host_matches_list, page_on};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UrlPattern {
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub host_suffix: Option<String>,
    #[serde(default)]
    pub path_prefix: Option<String>,
    #[serde(default)]
    pub query_contains: Option<String>,
}

impl UrlPattern {
    pub fn matches(&self, raw: &str) -> bool {
        let Ok(url) = Url::parse(raw) else {
            return false;
        };
        let Some(host) = url.host_str() else {
            return false;
        };
        let host_lower = host.to_ascii_lowercase();
        if let Some(expected) = self.host.as_deref()
            && host_lower != expected.to_ascii_lowercase()
        {
            return false;
        }
        if let Some(suffix) = self.host_suffix.as_deref() {
            let suffix = suffix.to_ascii_lowercase();
            if host_lower != suffix && !host_lower.ends_with(&format!(".{suffix}")) {
                return false;
            }
        }
        if let Some(prefix) = self.path_prefix.as_deref()
            && !url.path().starts_with(prefix)
        {
            return false;
        }
        if let Some(needle) = self.query_contains.as_deref() {
            let query = url.query().unwrap_or("");
            if !query.contains(needle) {
                return false;
            }
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadEventKind {
    Started,
    Finished,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserClosePolicy {
    #[default]
    Cancel,
    Continue,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostMessageRule {
    #[serde(default)]
    pub origin_hosts: Vec<String>,
    #[serde(default)]
    pub require_keys: Vec<String>,
    #[serde(default)]
    pub match_fields: BTreeMap<String, String>,
    #[serde(default)]
    pub apply_cookie_field: Option<String>,
    #[serde(default)]
    pub cookie_domain: Option<String>,
}

impl PostMessageRule {
    pub fn matches(
        &self,
        origin: &str,
        payload: &Map<String, Value>,
        fallback_hosts: &[String],
    ) -> bool {
        if self.require_keys.is_empty()
            && self.match_fields.is_empty()
            && self.apply_cookie_field.is_none()
        {
            return false;
        }
        let hosts = if self.origin_hosts.is_empty() {
            fallback_hosts
        } else {
            &self.origin_hosts
        };
        if !page_on(origin, hosts) {
            return false;
        }
        for key in &self.require_keys {
            if !has_non_empty_field(payload, key) {
                return false;
            }
        }
        for (key, expected) in &self.match_fields {
            if payload.get(key).and_then(Value::as_str) != Some(expected.as_str()) {
                return false;
            }
        }
        if let Some(cookie_key) = self.apply_cookie_field.as_deref()
            && payload
                .get(cookie_key)
                .and_then(Value::as_str)
                .is_none_or(|v| v.trim().is_empty())
        {
            return false;
        }
        true
    }
}

fn has_non_empty_field(payload: &Map<String, Value>, key: &str) -> bool {
    match payload.get(key) {
        Some(Value::String(s)) => !s.trim().is_empty(),
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(_)) => true,
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        Some(Value::Null) | None => false,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseRules {
    #[serde(default)]
    pub url_matches: Vec<UrlPattern>,
    #[serde(default)]
    pub url_leaves_hosts: Vec<String>,
    #[serde(default)]
    pub on_load: Option<LoadEventKind>,
    #[serde(default)]
    pub post_message: Option<PostMessageRule>,
    #[serde(default)]
    pub manual_done: bool,
    #[serde(default)]
    pub on_user_close: UserClosePolicy,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowEvent {
    pub reason: String,
    #[serde(default)]
    pub url: Option<String>,
}

impl WindowEvent {
    pub fn new(reason: impl Into<String>, url: Option<String>) -> Self {
        Self {
            reason: reason.into(),
            url,
        }
    }
}

impl CloseRules {
    pub fn check_navigation(&self, raw: &str) -> Option<WindowEvent> {
        if self.url_matches.iter().any(|rule| rule.matches(raw)) {
            return Some(WindowEvent::new("matched_url", Some(raw.to_string())));
        }
        if !self.url_leaves_hosts.is_empty()
            && let Ok(url) = Url::parse(raw)
            && let Some(host) = url.host_str()
            && !host_matches_list(host, &self.url_leaves_hosts)
        {
            return Some(WindowEvent::new("left_host", Some(raw.to_string())));
        }
        None
    }

    pub fn check_load(&self, kind: LoadEventKind, raw: &str) -> Option<WindowEvent> {
        if self.on_load == Some(kind) {
            return Some(WindowEvent::new("page_loaded", Some(raw.to_string())));
        }
        None
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenTrigger {
    #[serde(default)]
    pub should_prompt: bool,
    #[serde(default)]
    pub supported_actions: Vec<String>,
    #[serde(default = "default_batch_size")]
    pub batch_size: u32,
    #[serde(default = "default_cooldown")]
    pub cooldown_sec: u64,
    #[serde(default)]
    pub title_key: Option<String>,
    #[serde(default)]
    pub prompt_key: Option<String>,
    #[serde(default = "default_width")]
    pub width: f64,
    #[serde(default = "default_height")]
    pub height: f64,
}

impl Default for OpenTrigger {
    fn default() -> Self {
        Self {
            should_prompt: false,
            supported_actions: Vec::new(),
            batch_size: default_batch_size(),
            cooldown_sec: default_cooldown(),
            title_key: None,
            prompt_key: None,
            width: default_width(),
            height: default_height(),
        }
    }
}

fn default_batch_size() -> u32 {
    20
}

fn default_cooldown() -> u64 {
    900
}

fn default_width() -> f64 {
    520.0
}

fn default_height() -> f64 {
    680.0
}

fn default_visible() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowOpenOptions {
    pub url: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default = "default_width")]
    pub width: f64,
    #[serde(default = "default_height")]
    pub height: f64,
    #[serde(default = "default_visible")]
    pub visible: bool,
    #[serde(default)]
    pub close_on: CloseRules,
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
