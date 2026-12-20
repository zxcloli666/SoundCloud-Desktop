use serde_json::json;

use super::*;
use crate::rules::PostMessageRule;

#[test]
fn about_blank_is_allowed_without_replacing_current_url() {
    let shared = Arc::new(Mutex::new(WindowShared::new(
        vec!["api-mobile.soundcloud.com".to_owned()],
        vec!["api-mobile.soundcloud.com".to_owned()],
        CloseRules {
            url_leaves_hosts: vec!["api-mobile.soundcloud.com".to_owned()],
            ..CloseRules::default()
        },
        "https://api-mobile.soundcloud.com/me".to_owned(),
        None,
    )));
    assert!(handle_navigation(&shared, "about:blank"));
    assert!(handle_navigation(&shared, "about:srcdoc"));
    assert_eq!(
        shared.lock().unwrap().current_url.as_deref(),
        Some("https://api-mobile.soundcloud.com/me")
    );
}

#[test]
fn page_load_before_wait_is_recorded_and_replayed() {
    let shared = Arc::new(Mutex::new(WindowShared::new(
        vec!["api-mobile.soundcloud.com".to_owned()],
        vec!["api-mobile.soundcloud.com".to_owned()],
        CloseRules {
            on_load: Some(LoadEventKind::Finished),
            ..CloseRules::default()
        },
        "https://api-mobile.soundcloud.com/me".to_owned(),
        None,
    )));
    handle_page_load(
        &shared,
        PageLoadEvent::Finished,
        "https://api-mobile.soundcloud.com/me".to_owned(),
    );
    let state = shared.lock().unwrap();
    let (kind, url) = state.last_load.clone().unwrap();
    assert_eq!(
        state.close_on.check_load(kind, &url),
        Some(WindowEvent::new(
            "page_loaded",
            Some("https://api-mobile.soundcloud.com/me".to_owned())
        ))
    );
    assert_eq!(
        state.pending_event,
        Some(WindowEvent::new(
            "page_loaded",
            Some("https://api-mobile.soundcloud.com/me".to_owned())
        ))
    );
}

#[test]
fn post_message_rule_queues_allowed_cookie_and_delivers_event() {
    let shared = Arc::new(Mutex::new(WindowShared::new(
        vec!["api.example.com".to_owned()],
        vec!["api.example.com".to_owned(), "check.example.net".to_owned()],
        CloseRules {
            post_message: Some(PostMessageRule {
                origin_hosts: vec!["check.example.net".to_owned()],
                require_keys: vec!["cookie".to_owned()],
                match_fields: Default::default(),
                apply_cookie_field: Some("cookie".to_owned()),
                cookie_domain: Some("api.example.com".to_owned()),
            }),
            ..CloseRules::default()
        },
        "https://check.example.net/verify".to_owned(),
        None,
    )));

    // Initial load message without cookie must not trigger.
    let load_msg = json!({
        "kind": "post_message",
        "origin": "https://check.example.net",
        "payload": { "eventType": "load", "responseType": "captcha" }
    });
    handle_ipc(&shared, &load_msg.to_string());
    assert!(shared.lock().unwrap().pending_event.is_none());
    assert!(shared.lock().unwrap().pending_cookies.is_empty());

    // Foreign origin must not trigger even with cookie.
    let foreign_msg = json!({
        "kind": "post_message",
        "origin": "https://evil.example.org",
        "payload": { "cookie": "tok=abc; Max-Age=3600; Domain=.example.com; Path=/; Secure" }
    });
    handle_ipc(&shared, &foreign_msg.to_string());
    assert!(shared.lock().unwrap().pending_event.is_none());
    assert!(shared.lock().unwrap().pending_cookies.is_empty());

    // Valid completion message from allowed origin queues normalized cookie and delivers event.
    let done_msg = json!({
        "kind": "post_message",
        "origin": "https://check.example.net",
        "payload": {
            "eventType": "passed",
            "cookie": "tok=secret123; Max-Age=3600; Domain=.example.com; Path=/; Secure; SameSite=Lax"
        }
    });
    handle_ipc(&shared, &done_msg.to_string());
    let state = shared.lock().unwrap();
    assert_eq!(
        state.pending_event,
        Some(WindowEvent::new(
            "post_message",
            Some("https://check.example.net/verify".to_owned())
        ))
    );
    assert_eq!(state.pending_cookies.len(), 1);
    assert_eq!(state.pending_cookies[0].name(), "tok");
    assert_eq!(state.pending_cookies[0].value(), "secret123");
    assert_eq!(state.pending_cookies[0].domain(), Some("api.example.com"));
    assert_eq!(state.pending_cookies[0].path(), Some("/"));
    assert_eq!(state.pending_cookies[0].secure(), Some(true));
}

#[test]
fn parse_allowed_cookie_rejects_foreign_domain_and_expired_cookies() {
    let allowed = vec!["api.example.com".to_owned()];
    assert_eq!(
        parse_allowed_cookie("tok=abc; Domain=evil.org; Path=/", None, &allowed),
        Err("foreign_cookie_domain")
    );
    assert_eq!(
        parse_allowed_cookie("tok=abc; Domain=example.com; Path=/", None, &allowed),
        Err("foreign_cookie_domain")
    );
    assert_eq!(
        parse_allowed_cookie(
            "tok=abc; Max-Age=0; Domain=.example.com; Path=/",
            Some("api.example.com"),
            &allowed
        ),
        Err("expired_cookie")
    );
    assert!(cookie_domain_applies_to_host(
        Some(".soundcloud.com"),
        "api-mobile.soundcloud.com"
    ));
    assert!(cookie_domain_applies_to_host(
        Some("api-mobile.soundcloud.com"),
        "api-mobile.soundcloud.com"
    ));
    assert!(!cookie_domain_applies_to_host(
        Some("geo.captcha-delivery.com"),
        "api-mobile.soundcloud.com"
    ));
}

#[test]
fn stealth_bridge_hides_webview_markers_and_avoids_window_globals() {
    let e1 = stealth::generate_event_name();
    let e2 = stealth::generate_event_name();
    assert_ne!(e1, e2);
    assert!(e1.starts_with("scd-ms-"));

    let script = stealth::build_bridge_script(&e1);
    assert!(script.contains(&e1));
    assert!(!script.contains("__BRIDGE_EVENT__"));
    assert!(!script.contains("__scdMobileSyncFetch"));
    assert!(script.contains("hideProperty(window, \"chrome\", \"webview\")"));
    assert!(script.contains("hideProperty(window, \"webkit\", \"messageHandlers\")"));

    #[cfg(target_os = "macos")]
    {
        let ua = stealth::platform_user_agent().expect("macOS Safari UA");
        assert!(ua.contains("Version/"));
        assert!(ua.contains("Safari/605.1.15"));
    }
}
