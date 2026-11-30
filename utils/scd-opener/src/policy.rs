use url::Url;

use crate::scheme::is_browser_url;

const OVERLAY_HOST: &str = "127.0.0.1";
const OVERLAY_PATH: &str = "/overlay";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationDecision {
    Allow,
    OfferBrowser,
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationPolicy {
    app_origin: Url,
    dev_origin: Option<Url>,
}

impl NavigationPolicy {
    pub fn new(app_origin: Url, dev_origin: Option<Url>) -> Self {
        Self {
            app_origin,
            dev_origin,
        }
    }

    pub fn loopback(port: u16, dev_origin: Option<&str>) -> Self {
        let app_origin = Url::parse(&format!("http://127.0.0.1:{port}"))
            .expect("loopback origin with port is a valid url");
        let dev_origin = dev_origin.and_then(|raw| Url::parse(raw).ok());
        Self {
            app_origin,
            dev_origin,
        }
    }

    pub fn decide(&self, url: &Url) -> NavigationDecision {
        decide_navigation(url, &self.app_origin, self.dev_origin.as_ref())
    }
}

pub fn decide_navigation(
    url: &Url,
    app_origin: &Url,
    dev_origin: Option<&Url>,
) -> NavigationDecision {
    if is_allowed(url, app_origin, dev_origin) {
        NavigationDecision::Allow
    } else if is_browser_url(url) {
        NavigationDecision::OfferBrowser
    } else {
        NavigationDecision::Block
    }
}

fn is_allowed(url: &Url, app_origin: &Url, dev_origin: Option<&Url>) -> bool {
    same_origin(url, app_origin)
        || is_blank(url)
        || is_obs_overlay(url)
        || dev_origin.is_some_and(|dev| same_origin(url, dev))
}

fn same_origin(url: &Url, target: &Url) -> bool {
    target.origin().is_tuple() && url.origin() == target.origin()
}

fn is_blank(url: &Url) -> bool {
    url.scheme() == "about" && matches!(url.path(), "blank" | "srcdoc")
}

fn is_obs_overlay(url: &Url) -> bool {
    url.scheme() == "http" && url.host_str() == Some(OVERLAY_HOST) && url.path() == OVERLAY_PATH
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP_PORT: u16 = 41234;

    fn url(raw: &str) -> Url {
        Url::parse(raw).unwrap()
    }

    fn app_url(path: &str) -> Url {
        url(&format!("http://127.0.0.1:{APP_PORT}{path}"))
    }

    fn policy(dev: Option<&str>) -> NavigationPolicy {
        NavigationPolicy::loopback(APP_PORT, dev)
    }

    #[test]
    fn the_app_origin_and_blank_frames_stay_in_the_window() {
        let policy = policy(None);
        for kept in [
            app_url("/"),
            app_url("/home"),
            app_url("/tray.html"),
            app_url("/#t=secret"),
            url("about:blank"),
            url("about:srcdoc"),
        ] {
            assert_eq!(policy.decide(&kept), NavigationDecision::Allow, "{kept}");
        }
    }

    #[test]
    fn the_obs_overlay_frame_is_the_only_other_loopback_page() {
        let policy = policy(None);
        assert_eq!(
            policy.decide(&url("http://127.0.0.1:4455/overlay?theme=glass")),
            NavigationDecision::Allow
        );
        for offered in [
            "http://127.0.0.1:51234/x.svg",
            "http://127.0.0.1:51234/css-assets/x.svg",
            "http://127.0.0.1:51234/overlay/x.svg",
            "https://127.0.0.1:4455/overlay",
            "https://127.0.0.1:41234/",
            "http://localhost:41234/",
            "http://localhost:4455/overlay",
            "http://scproxy-3.localhost:51235/img/abc",
        ] {
            assert_eq!(
                policy.decide(&url(offered)),
                NavigationDecision::OfferBrowser,
                "{offered}"
            );
        }
        assert_eq!(
            policy.decide(&url("scproxy://localhost/abc")),
            NavigationDecision::Block
        );
    }

    #[test]
    fn other_origins_and_schemes_leave_the_window() {
        let policy = policy(None);
        for offered in [
            "http://tauri.localhost/",
            "https://tauri.localhost/",
            "http://tauri.localhost:8080/",
            "https://soundcloud.com/discover",
            "https://api.scnative.dev/health",
        ] {
            assert_eq!(
                policy.decide(&url(offered)),
                NavigationDecision::OfferBrowser,
                "{offered}"
            );
        }
        for blocked in [
            "tauri://localhost/",
            "data:text/html,<p>x</p>",
            "file:///etc/passwd",
            "blob:https://evil.example/1",
            "about:config",
            "sc://auth?code=1",
            "x-apple.systempreferences:com.apple.preference.security",
            "ms-settings:privacy-microphone",
        ] {
            assert_eq!(
                policy.decide(&url(blocked)),
                NavigationDecision::Block,
                "{blocked}"
            );
        }
    }

    #[test]
    fn the_dev_server_counts_only_when_given() {
        let with_dev = policy(Some("http://localhost:1420"));
        let without_dev = policy(None);
        assert_eq!(
            with_dev.decide(&url("http://localhost:1420/home")),
            NavigationDecision::Allow
        );
        assert_eq!(
            with_dev.decide(&url("http://localhost:1421/")),
            NavigationDecision::OfferBrowser
        );
        assert_eq!(
            without_dev.decide(&url("http://localhost:1420/home")),
            NavigationDecision::OfferBrowser
        );
    }

    #[test]
    fn only_web_and_contact_links_are_offered_to_the_browser() {
        let policy = policy(None);
        for offered in [
            "https://example.com/x",
            "http://example.com",
            "mailto:a@b.c",
            "tel:+100",
        ] {
            assert_eq!(
                policy.decide(&url(offered)),
                NavigationDecision::OfferBrowser,
                "{offered}"
            );
        }
        for refused in [
            "file:///etc/passwd",
            "data:text/plain,x",
            "scproxy://localhost/x",
            "javascript:alert(1)",
            "mailto:",
            "tel:",
        ] {
            assert_eq!(
                policy.decide(&url(refused)),
                NavigationDecision::Block,
                "{refused}"
            );
        }
    }
}
