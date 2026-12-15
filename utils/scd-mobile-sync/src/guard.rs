use std::cell::Cell;

use serde::{Deserialize, Serialize};
use url::{Host, Url};

const METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];
const LOCAL_SUFFIXES: [&str; 9] = [
    ".localhost",
    ".local",
    ".internal",
    ".lan",
    ".home",
    ".corp",
    ".intranet",
    ".private",
    ".arpa",
];
const FORBIDDEN_REQUEST_HEADERS: [&str; 3] = ["host", "cookie", "set-cookie"];
const MAX_BODY: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchRequest {
    pub url: String,
    pub method: String,
    #[serde(default)]
    pub headers: Vec<(String, String)>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchResponse {
    pub status: u16,
    #[serde(default)]
    pub headers: Vec<(String, String)>,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Denied {
    #[error("not_https")]
    NotHttps,
    #[error("bad_url")]
    BadUrl,
    #[error("ip_literal")]
    IpLiteral,
    #[error("foreign_host")]
    ForeignHost,
    #[error("bad_method")]
    BadMethod,
    #[error("bad_header")]
    BadHeader,
    #[error("body_too_big")]
    BodyTooBig,
    #[error("too_many_calls")]
    TooManyCalls,
    #[error("no_consent")]
    NoConsent,
}

impl Denied {
    pub fn code(&self) -> &'static str {
        match self {
            Denied::NotHttps => "not_https",
            Denied::BadUrl => "bad_url",
            Denied::IpLiteral => "ip_literal",
            Denied::ForeignHost => "foreign_host",
            Denied::BadMethod => "bad_method",
            Denied::BadHeader => "bad_header",
            Denied::BodyTooBig => "body_too_big",
            Denied::TooManyCalls => "too_many_calls",
            Denied::NoConsent => "no_consent",
        }
    }
}

pub struct Guard {
    allowed_hosts: Vec<String>,
    page_hosts: Vec<String>,
    max_calls: u32,
    calls: Cell<u32>,
}

impl Guard {
    pub fn new(allowed_hosts: &[String], page_hosts: &[String], max_calls: u32) -> Self {
        Self {
            allowed_hosts: allowed_hosts
                .iter()
                .map(|host| host.to_ascii_lowercase())
                .collect(),
            page_hosts: page_hosts
                .iter()
                .map(|host| host.to_ascii_lowercase())
                .collect(),
            max_calls,
            calls: Cell::new(0),
        }
    }

    pub fn check_fetch(&self, request: &FetchRequest) -> Result<(), Denied> {
        let calls = self.calls.get() + 1;
        self.calls.set(calls);
        if calls > self.max_calls {
            return Err(Denied::TooManyCalls);
        }
        check_https_host(&request.url, &self.allowed_hosts, false)?;
        if !METHODS.contains(&request.method.to_ascii_uppercase().as_str()) {
            return Err(Denied::BadMethod);
        }
        if request.headers.iter().any(|(name, _)| {
            FORBIDDEN_REQUEST_HEADERS
                .iter()
                .any(|blocked| name.eq_ignore_ascii_case(blocked))
        }) {
            return Err(Denied::BadHeader);
        }
        if request
            .body
            .as_deref()
            .is_some_and(|body| body.len() > MAX_BODY)
        {
            return Err(Denied::BodyTooBig);
        }
        Ok(())
    }

    pub fn check_page(&self, raw: &str) -> Result<(), Denied> {
        check_https_host(raw, &self.page_hosts, true)
    }
}

fn check_https_host(raw: &str, hosts: &[String], allow_empty: bool) -> Result<(), Denied> {
    let url = Url::parse(raw).map_err(|_| Denied::BadUrl)?;
    if url.scheme() != "https" {
        return Err(Denied::NotHttps);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(Denied::BadUrl);
    }
    if url.port().is_some() {
        return Err(Denied::BadUrl);
    }
    match url.host() {
        Some(Host::Domain(name)) if !valid_host(name) => Err(Denied::BadUrl),
        Some(Host::Domain(name)) => {
            if hosts.is_empty() {
                if allow_empty {
                    Ok(())
                } else {
                    Err(Denied::ForeignHost)
                }
            } else if host_matches_list(name, hosts) {
                Ok(())
            } else {
                Err(Denied::ForeignHost)
            }
        }
        Some(_) => Err(Denied::IpLiteral),
        None => Err(Denied::BadUrl),
    }
}

pub fn host_matches_list(name: &str, hosts: &[String]) -> bool {
    let lower = name.to_ascii_lowercase();
    hosts.iter().any(|host| {
        let host = host.to_ascii_lowercase();
        lower == host || lower.ends_with(&format!(".{host}"))
    })
}

pub fn valid_host_list(hosts: &[String]) -> bool {
    hosts.iter().all(|host| valid_host(host))
}

pub fn valid_host(host: &str) -> bool {
    let Ok(url) = Url::parse(&format!("https://{host}/")) else {
        return false;
    };
    let Some(Host::Domain(name)) = url.host() else {
        return false;
    };
    name == host.to_ascii_lowercase()
        && name.contains('.')
        && !name.ends_with('.')
        && !LOCAL_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
}

pub fn page_on(raw: &str, page_hosts: &[String]) -> bool {
    check_https_host(raw, page_hosts, true).is_ok()
}

pub fn strip_sensitive_response_headers(headers: Vec<(String, String)>) -> Vec<(String, String)> {
    headers
        .into_iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case("set-cookie"))
        .collect()
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
