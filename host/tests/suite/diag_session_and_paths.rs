use crate::common;
#[path = "diag_session_support/instance_lock.rs"]
mod instance_lock;

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_diag::diag::Bundle;
use scd_host::Setup;
use serde_json::{Value, json};

fn diag_answer(hit: &Hit) -> Reply {
    match hit.path.split('?').next() {
        Some("/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        Some("/diag/bundles") => Reply::json(500, r#"{"error":"save_to_file"}"#),
        _ => common::answer(hit),
    }
}

async fn wait_until(what: &str, mut check: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("timed out waiting for {what}");
}

async fn build_bundle(fixture: &common::Fixture, cookie: &str) -> Bundle {
    let reply = fixture
        .rpc(cookie, "diag.send_report", json!({ "trigger": "manual" }))
        .await;
    assert_eq!(reply["kind"], "file");
    let path = PathBuf::from(reply["file"].as_str().unwrap());
    let raw = fs::read(&path).unwrap();
    let bundle: Bundle = serde_json::from_slice(&raw).unwrap();
    assert_eq!(bundle.check(), Ok(()));
    bundle
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn diag_bundle_reflects_auth_premium_quality_and_locale_changes() {
    let downloads = tempfile::tempdir().unwrap();
    let downloads_path = downloads.path().to_path_buf();
    let server = Server::start(diag_answer).await;
    let status = Server::closed().await;
    let api_base = server.base.clone();

    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &status);
        setup.diag.downloads_dir = Some(downloads_path);
    })
    .await;
    let cookie = fixture.login().await;
    let store = fixture.host.app().store().clone();

    wait_until("premium session ready", || {
        store
            .get("auth.session")
            .is_some_and(|s| s.value["logged_in"] == true && s.value["premium"] == true)
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "language": "ru", "stream_quality": "hq" }),
        )
        .await;
    let first = build_bundle(&fixture, &cookie).await;
    assert!(first.session.logged_in);
    assert!(first.session.premium);
    assert_eq!(first.session.quality, "hq");
    assert_eq!(first.app.locale, "ru");

    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "language": "en", "stream_quality": "sq" }),
        )
        .await;
    let second = build_bundle(&fixture, &cookie).await;
    assert!(second.session.logged_in);
    assert!(second.session.premium);
    assert_eq!(second.session.quality, "sq");
    assert_eq!(second.app.locale, "en");

    fixture.rpc(&cookie, "auth.logout", Value::Null).await;
    wait_until("logged out", || {
        store
            .get("auth.session")
            .is_some_and(|s| s.value["logged_in"] == false)
    })
    .await;
    let third = build_bundle(&fixture, &cookie).await;
    assert!(!third.session.logged_in);
    assert!(!third.session.premium);
    assert_eq!(third.app.locale, "en");

    drop(fixture);
    drop(server);
}

#[test]
fn installed_setup_uses_platform_log_dir_and_chat_keychain_service() {
    let setup = Setup::installed().unwrap();
    #[cfg(target_os = "macos")]
    assert_eq!(
        setup.log_dir,
        dirs::home_dir()
            .unwrap()
            .join("Library")
            .join("Logs")
            .join(Setup::app_identifier())
    );
    #[cfg(not(target_os = "macos"))]
    assert_eq!(
        setup.log_dir,
        dirs::data_local_dir()
            .unwrap()
            .join(Setup::app_identifier())
            .join("logs")
    );
    assert!(setup.ffmpeg);
    assert_eq!(
        setup.keychain.service,
        format!(
            "{}{}",
            Setup::app_identifier(),
            scd_keychain::KEYCHAIN_SUFFIX
        )
    );
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn host_acquires_ffmpeg_from_cache_ffmpeg_dir() {
    use std::os::unix::fs::PermissionsExt;

    const FAKE_FFMPEG: &str = r#"#!/bin/sh
if [ "$1" = "-version" ]; then
  touch "$(dirname "$0")/ffmpeg-invoked"
  exit 0
fi
if [ "$1" = "-hide_banner" ] && [ "$2" = "-encoders" ]; then
  echo " A....D libmp3lame"
  exit 0
fi
exit 0
"#;

    let fixture = common::start_custom(
        |dir| {
            let ffmpeg_dir = dir.join("cache").join("ffmpeg");
            fs::create_dir_all(&ffmpeg_dir).unwrap();
            let bin = ffmpeg_dir.join("ffmpeg");
            fs::write(&bin, FAKE_FFMPEG).unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        },
        |setup| {
            setup.ffmpeg = true;
        },
    )
    .await;

    let app = fixture.host.app().clone();
    let marker = fixture
        .dir
        .path()
        .join("cache")
        .join("ffmpeg")
        .join("ffmpeg-invoked");
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let status = app
            .dispatch("cache.transcode_status", Value::Null)
            .await
            .unwrap();
        if status["ffmpeg"] == "ready" && marker.is_file() {
            break;
        }
        assert!(Instant::now() < end, "ffmpeg not ready: {status}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(marker.is_file());
}
