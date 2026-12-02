mod common;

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
async fn reveal_and_open_dir_enforce_allowed_roots_and_types() {
    let h = Harness::new();
    let log_file = h.log_dir.join("desktop.log");
    let cache_sub = h.cache_dir.join("tracks");
    let outside_file = h.outside_dir.join("secret.txt");
    std::fs::write(&log_file, "log").unwrap();
    std::fs::create_dir_all(&cache_sub).unwrap();
    std::fs::write(&outside_file, "secret").unwrap();

    h.app
        .dispatch(
            "opener.reveal",
            json!({ "path": log_file.to_string_lossy() }),
        )
        .await
        .unwrap();
    h.app
        .dispatch(
            "opener.open_dir",
            json!({ "path": cache_sub.to_string_lossy() }),
        )
        .await
        .unwrap();
    assert_eq!(
        h.taken(),
        vec![
            OpenAction::Reveal(std::fs::canonicalize(&log_file).unwrap()),
            OpenAction::OpenDir(std::fs::canonicalize(&cache_sub).unwrap()),
        ]
    );

    let not_dir = h
        .app
        .dispatch(
            "opener.open_dir",
            json!({ "path": log_file.to_string_lossy() }),
        )
        .await
        .unwrap_err();
    assert_eq!(not_dir.code, "not_dir");

    let outside = h
        .app
        .dispatch(
            "opener.reveal",
            json!({ "path": outside_file.to_string_lossy() }),
        )
        .await
        .unwrap_err();
    assert_eq!(outside.code, "outside_roots");

    let dotdot = h.data_dir.join("..").join("outside").join("secret.txt");
    let escaped = h
        .app
        .dispatch("opener.reveal", json!({ "path": dotdot.to_string_lossy() }))
        .await
        .unwrap_err();
    assert_eq!(escaped.code, "outside_roots");

    let missing = h
        .app
        .dispatch(
            "opener.reveal",
            json!({ "path": h.log_dir.join("none.log").to_string_lossy() }),
        )
        .await
        .unwrap_err();
    assert_eq!(missing.code, "not_found");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let escape_link = h.data_dir.join("escape");
        symlink(&outside_file, &escape_link).unwrap();
        let sym_err = h
            .app
            .dispatch(
                "opener.reveal",
                json!({ "path": escape_link.to_string_lossy() }),
            )
            .await
            .unwrap_err();
        assert_eq!(sym_err.code, "outside_roots");
    }

    assert!(h.taken().is_empty());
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

#[tokio::test]
async fn trusted_reveal_allows_outside_roots_while_ui_rpc_refuses() {
    let h = Harness::new();
    let outside_file = h.outside_dir.join("scd-diagnostics-20261202-120000.json");
    std::fs::write(&outside_file, "{}").unwrap();

    let err = h
        .app
        .dispatch(
            "opener.reveal",
            json!({ "path": outside_file.to_string_lossy() }),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code, "outside_roots");
    assert!(h.taken().is_empty());

    h.handle.reveal_trusted(&outside_file).unwrap();
    assert_eq!(
        h.taken(),
        vec![OpenAction::Reveal(
            std::fs::canonicalize(&outside_file).unwrap()
        )]
    );

    assert!(matches!(
        h.handle.reveal_trusted(&h.outside_dir.join("missing.json")),
        Err(scd_opener::OpenerError::NotFound(_))
    ));
    assert!(matches!(
        h.handle
            .reveal_trusted(std::path::Path::new("relative.json")),
        Err(scd_opener::OpenerError::OutsideRoots(_))
    ));
    assert!(h.taken().is_empty());
}
