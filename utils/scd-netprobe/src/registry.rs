use http::Uri;
#[cfg(any(target_os = "windows", test))]
use hyper_util::client::proxy::matcher::Matcher;
use sc_net::wreq;

#[cfg(any(target_os = "windows", test))]
pub fn registry_matcher(server: &str, overrides: &str) -> Matcher {
    let mut builder = Matcher::builder().no(bypass_list(overrides));
    let (http, https) = registry_servers(server);
    if let Some(http) = http {
        builder = builder.http(http);
    }
    if let Some(https) = https {
        builder = builder.https(https);
    }
    builder.build()
}

pub fn registry_proxy(server: &str, overrides: &str, dst: &Uri) -> Option<wreq::Proxy> {
    let proxy = match registry_servers(server) {
        (Some(http), Some(https)) if http == https => wreq::Proxy::all(with_scheme(http)),
        (Some(http), Some(_)) if dst.scheme_str() == Some("http") => {
            wreq::Proxy::http(with_scheme(http))
        }
        (_, Some(https)) => wreq::Proxy::https(with_scheme(https)),
        (Some(http), None) => wreq::Proxy::http(with_scheme(http)),
        (None, None) => return None,
    };
    let bypass = wreq::NoProxy::from_string(&bypass_list(overrides));
    proxy.ok().map(|proxy| proxy.no_proxy(bypass))
}

fn registry_servers(server: &str) -> (Option<&str>, Option<&str>) {
    let server = server.trim();
    if server.is_empty() {
        return (None, None);
    }
    if !server.contains('=') {
        return (Some(server), Some(server));
    }
    let mut servers = (None, None);
    for (scheme, address) in server.split(';').filter_map(|entry| entry.split_once('=')) {
        match scheme.trim() {
            "http" => servers.0 = Some(address.trim()),
            "https" => servers.1 = Some(address.trim()),
            _ => {}
        }
    }
    servers
}

fn bypass_list(overrides: &str) -> String {
    overrides
        .split(';')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(",")
        .replace("*.", "")
}

fn with_scheme(address: &str) -> String {
    if address.contains("://") {
        address.to_string()
    } else {
        format!("http://{address}")
    }
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
