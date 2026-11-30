use hyper_util::client::proxy::matcher::Matcher;

use super::registry_matcher;
use crate::proxy::intercept;

fn proxy_url(matcher: &Matcher, url: &str) -> Option<String> {
    intercept(matcher, &url.parse().unwrap())
}

#[test]
fn the_proxy_the_system_names_is_used_except_for_bypassed_hosts() {
    let matcher = Matcher::builder()
        .all("127.0.0.1:10809")
        .no("localhost,example.org")
        .build();
    assert_eq!(
        proxy_url(&matcher, "https://api.scnative.dev/me").as_deref(),
        Some("http://127.0.0.1:10809/")
    );
    assert_eq!(proxy_url(&matcher, "https://example.org/x"), None);
}

#[test]
fn a_socks_proxy_keeps_its_scheme() {
    let matcher = Matcher::builder().all("socks5://127.0.0.1:10808").build();
    assert_eq!(
        proxy_url(&matcher, "https://api.scnative.dev/").as_deref(),
        Some("socks5://127.0.0.1:10808/")
    );
}

#[test]
fn a_per_protocol_windows_setting_sends_each_scheme_to_its_own_proxy() {
    let matcher = registry_matcher("http=127.0.0.1:8080;https=127.0.0.1:8081", "");
    assert_eq!(
        proxy_url(&matcher, "https://api.scnative.dev/").as_deref(),
        Some("http://127.0.0.1:8081/")
    );
    assert_eq!(
        proxy_url(&matcher, "http://api.scnative.dev/").as_deref(),
        Some("http://127.0.0.1:8080/")
    );
}

#[test]
fn a_windows_setting_for_one_scheme_leaves_the_other_direct() {
    let matcher = registry_matcher("https=127.0.0.1:8080", "");
    assert_eq!(
        proxy_url(&matcher, "https://api.scnative.dev/").as_deref(),
        Some("http://127.0.0.1:8080/")
    );
    assert_eq!(proxy_url(&matcher, "http://api.scnative.dev/"), None);
}

#[test]
fn a_socks_only_windows_setting_means_no_proxy() {
    let matcher = registry_matcher("socks=127.0.0.1:1080", "");
    assert_eq!(proxy_url(&matcher, "https://api.scnative.dev/"), None);
}

#[test]
fn a_plain_windows_setting_covers_both_schemes_except_the_overrides() {
    let matcher = registry_matcher("127.0.0.1:10809", "localhost;*.example.org;<local>");
    assert_eq!(
        proxy_url(&matcher, "https://api.scnative.dev/").as_deref(),
        Some("http://127.0.0.1:10809/")
    );
    assert_eq!(proxy_url(&matcher, "https://cdn.example.org/x"), None);
}
