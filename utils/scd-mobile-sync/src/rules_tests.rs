use serde_json::json;

use super::*;

#[test]
fn matches_declarative_url_patterns_and_leave_host_rules() {
    let rules = CloseRules {
        url_matches: vec![UrlPattern {
            host: None,
            host_suffix: Some("example.org".to_owned()),
            path_prefix: Some("/done".to_owned()),
            query_contains: Some("ok=1".to_owned()),
        }],
        url_leaves_hosts: vec!["challenge.example.net".to_owned()],
        on_load: Some(LoadEventKind::Finished),
        post_message: None,
        manual_done: true,
        on_user_close: UserClosePolicy::Cancel,
    };

    assert_eq!(
        rules.check_navigation("https://app.example.org/done/now?ok=1&x=2"),
        Some(WindowEvent::new(
            "matched_url",
            Some("https://app.example.org/done/now?ok=1&x=2".to_owned())
        ))
    );
    assert_eq!(
        rules.check_navigation("https://geo.challenge.example.net/step2"),
        None
    );
    assert_eq!(
        rules.check_navigation("https://other.example.com/back"),
        Some(WindowEvent::new(
            "left_host",
            Some("https://other.example.com/back".to_owned())
        ))
    );
    assert_eq!(
        rules.check_load(LoadEventKind::Started, "https://geo.challenge.example.net/"),
        None
    );
    assert_eq!(
        rules.check_load(
            LoadEventKind::Finished,
            "https://geo.challenge.example.net/"
        ),
        Some(WindowEvent::new(
            "page_loaded",
            Some("https://geo.challenge.example.net/".to_owned())
        ))
    );
}

#[test]
fn matches_post_message_origin_and_required_fields() {
    let rule = PostMessageRule {
        origin_hosts: vec!["challenge.example.net".to_owned()],
        require_keys: vec!["cookie".to_owned()],
        match_fields: [("eventType".to_owned(), "passed".to_owned())]
            .into_iter()
            .collect(),
        apply_cookie_field: Some("cookie".to_owned()),
        cookie_domain: Some("api.example.com".to_owned()),
    };
    let ok_payload = json!({ "eventType": "passed", "cookie": "k=v; Path=/" })
        .as_object()
        .unwrap()
        .clone();
    let empty_cookie = json!({ "eventType": "passed", "cookie": "   " })
        .as_object()
        .unwrap()
        .clone();
    let wrong_event = json!({ "eventType": "load", "cookie": "k=v; Path=/" })
        .as_object()
        .unwrap()
        .clone();

    assert!(rule.matches("https://geo.challenge.example.net", &ok_payload, &[]));
    assert!(!rule.matches("https://evil.example.org", &ok_payload, &[]));
    assert!(!rule.matches("https://geo.challenge.example.net", &empty_cookie, &[]));
    assert!(!rule.matches("https://geo.challenge.example.net", &wrong_event, &[]));
}
