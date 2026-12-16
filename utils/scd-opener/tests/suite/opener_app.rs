use crate::common;

use scd_opener::{NavigationPolicy, OpenAction, OpenerOffer, SLICE_KEY};
use serde_json::{Value, json};

use common::Harness;

#[tokio::test]
async fn offer_slice_holds_one_pending_offer_and_answer_controls_opening() {
    let h = Harness::new();
    let policy = NavigationPolicy::loopback(41234, None);

    assert_eq!(SLICE_KEY, "opener.offer");
    assert_eq!(h.handle.slice().get(), OpenerOffer { url: None });
    assert!(
        h.handle
            .handle_navigation(&policy, "http://127.0.0.1:41234/home")
    );
    assert!(h.handle.handle_navigation(&policy, "about:blank"));
    assert!(
        h.handle
            .handle_navigation(&policy, "http://127.0.0.1:4455/overlay?theme=glass")
    );
    assert_eq!(h.handle.slice().get(), OpenerOffer { url: None });

    assert!(!h.handle.handle_navigation(&policy, "javascript:alert(1)"));
    assert!(!h.handle.handle_navigation(&policy, "file:///etc/passwd"));
    assert_eq!(h.handle.slice().get(), OpenerOffer { url: None });

    assert!(
        !h.handle
            .handle_navigation(&policy, "https://example.com/first")
    );
    assert_eq!(
        h.handle.slice().get(),
        OpenerOffer {
            url: Some("https://example.com/first".to_owned()),
        }
    );

    assert!(
        !h.handle
            .handle_navigation(&policy, "https://example.com/second")
    );
    assert_eq!(
        h.handle.slice().get(),
        OpenerOffer {
            url: Some("https://example.com/first".to_owned()),
        }
    );

    let snapshot = h.app.snapshot(&[SLICE_KEY.to_owned()]);
    assert_eq!(snapshot.slices.len(), 1);
    assert_eq!(
        *snapshot.slices[0].value,
        json!({ "url": "https://example.com/first" })
    );

    let out = h
        .app
        .dispatch("opener.answer", json!({ "open": false }))
        .await
        .unwrap();
    assert_eq!(out, Value::Null);
    assert_eq!(h.handle.slice().get(), OpenerOffer { url: None });
    assert!(h.taken().is_empty());

    h.handle
        .handle_new_window(&policy, "mailto:help@scnative.dev");
    assert_eq!(
        h.handle.slice().get(),
        OpenerOffer {
            url: Some("mailto:help@scnative.dev".to_owned()),
        }
    );

    h.app
        .dispatch("opener.answer", json!({ "open": true }))
        .await
        .unwrap();
    assert_eq!(h.handle.slice().get(), OpenerOffer { url: None });
    assert_eq!(
        h.taken(),
        vec![OpenAction::OpenUrl("mailto:help@scnative.dev".to_owned())]
    );

    h.app
        .dispatch("opener.answer", json!({ "open": true }))
        .await
        .unwrap();
    assert!(h.taken().is_empty());
}

#[tokio::test]
async fn offer_rpc_queues_one_url_for_confirmation() {
    let h = Harness::new();
    let url = "https://discord.gg/xQcGBP8fGG";

    assert_eq!(
        h.app
            .dispatch("opener.offer", json!({ "url": "javascript:alert(1)" }))
            .await
            .unwrap(),
        json!(false)
    );
    assert_eq!(h.handle.slice().get(), OpenerOffer { url: None });

    assert_eq!(
        h.app
            .dispatch("opener.offer", json!({ "url": url }))
            .await
            .unwrap(),
        json!(true)
    );
    assert_eq!(
        h.handle.slice().get(),
        OpenerOffer {
            url: Some(url.to_owned()),
        }
    );

    assert_eq!(
        h.app
            .dispatch("opener.offer", json!({ "url": "https://example.com/next" }))
            .await
            .unwrap(),
        json!(false)
    );
    assert_eq!(h.handle.slice().get().url.as_deref(), Some(url));

    h.app
        .dispatch("opener.answer", json!({ "open": true }))
        .await
        .unwrap();
    assert_eq!(h.handle.slice().get(), OpenerOffer { url: None });
    assert_eq!(h.taken(), vec![OpenAction::OpenUrl(url.to_owned())]);
}

#[tokio::test]
async fn failed_answer_still_clears_pending_offer() {
    let h = Harness::failing();
    let policy = NavigationPolicy::loopback(41234, None);

    assert!(
        !h.handle
            .handle_navigation(&policy, "https://example.com/fail")
    );
    assert_eq!(
        h.handle.slice().get(),
        OpenerOffer {
            url: Some("https://example.com/fail".to_owned()),
        }
    );

    let err = h
        .app
        .dispatch("opener.answer", json!({ "open": true }))
        .await
        .unwrap_err();
    assert_eq!(err.code, "internal");
    assert_eq!(h.handle.slice().get(), OpenerOffer { url: None });
}

#[tokio::test]
async fn open_url_rpc_and_handle_respect_scheme_allowlist() {
    let h = Harness::new();

    h.app
        .dispatch(
            "opener.open_url",
            json!({ "url": "https://soundcloud.com/discover" }),
        )
        .await
        .unwrap();
    assert_eq!(
        h.taken(),
        vec![OpenAction::OpenUrl(
            "https://soundcloud.com/discover".to_owned()
        )]
    );

    h.handle.open_url("mailto:a@b.c").unwrap();
    h.handle.open_url("tel:+12345").unwrap();
    assert_eq!(
        h.taken(),
        vec![
            OpenAction::OpenUrl("mailto:a@b.c".to_owned()),
            OpenAction::OpenUrl("tel:+12345".to_owned()),
        ]
    );

    for bad in [
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone",
        "ms-settings:privacy-microphone",
        "file:///etc/passwd",
        "data:text/plain,hi",
        "javascript:alert(1)",
        "blob:https://evil.example/1",
        "sc://auth?code=1",
        "custom://x",
    ] {
        assert!(h.handle.open_url(bad).is_err(), "{bad}");
    }
    assert!(h.taken().is_empty());
}

#[tokio::test]
async fn open_settings_rpc_builds_os_url_or_returns_unsupported() {
    let h = Harness::new();
    let result = h
        .app
        .dispatch("opener.open_settings", json!({ "page": "microphone" }))
        .await;

    #[cfg(target_os = "macos")]
    {
        assert_eq!(result.unwrap(), Value::Null);
        assert_eq!(
            h.taken(),
            vec![OpenAction::OpenUrl(
                "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
                    .to_owned()
            )]
        );
    }
    #[cfg(target_os = "windows")]
    {
        assert_eq!(result.unwrap(), Value::Null);
        assert_eq!(
            h.taken(),
            vec![OpenAction::OpenUrl(
                "ms-settings:privacy-microphone".to_owned()
            )]
        );
    }
    #[cfg(target_os = "linux")]
    {
        let err = result.unwrap_err();
        assert_eq!(err.code, "unsupported");
        assert!(h.taken().is_empty());
    }
}

#[tokio::test]
async fn rpc_rejects_unknown_fields() {
    let h = Harness::new();
    let err = h
        .app
        .dispatch(
            "opener.offer",
            json!({ "url": "https://example.com", "extra": 1 }),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code, "bad_args");

    let err = h
        .app
        .dispatch("opener.answer", json!({ "open": true, "extra": 1 }))
        .await
        .unwrap_err();
    assert_eq!(err.code, "bad_args");

    let err = h
        .app
        .dispatch("opener.reveal", json!({ "path": "/tmp", "extra": 1 }))
        .await
        .unwrap_err();
    assert_eq!(err.code, "bad_args");

    let err = h
        .app
        .dispatch("opener.open_dir", json!({ "path": "/tmp", "extra": 1 }))
        .await
        .unwrap_err();
    assert_eq!(err.code, "bad_args");

    let err = h
        .app
        .dispatch(
            "opener.open_settings",
            json!({ "page": "microphone", "extra": 1 }),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code, "bad_args");

    let err = h
        .app
        .dispatch("opener.open_settings", json!({ "page": "camera" }))
        .await
        .unwrap_err();
    assert_eq!(err.code, "bad_args");
}
