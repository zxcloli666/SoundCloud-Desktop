use crate::common;

use std::fs;
use std::future::Future;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use reqwest::StatusCode;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_api::{Api, Call};
use sc_diag::diag::{Bundle, ErrorKind};
use scd_opener::OpenAction;
use serde_json::{Value, json};
use tempfile::TempDir;

use common::{Fixture, Socket, slice, subscribe};

const DEADLINE: Duration = Duration::from_secs(30);

fn run_test<F, Fut>(body: F)
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Vec<TempDir>>,
{
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let dirs = runtime.block_on(body());
    runtime.shutdown_timeout(Duration::from_secs(10));
    drop(dirs);
}

async fn wait_until(what: &str, mut check: impl AsyncFnMut() -> bool) {
    let end = Instant::now() + DEADLINE;
    while Instant::now() < end {
        if check().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("{what} did not happen within {DEADLINE:?}");
}

async fn next_slice_within(socket: &mut Socket, key: &str) -> Value {
    let end = Instant::now() + DEADLINE;
    loop {
        let remaining = end.saturating_duration_since(Instant::now());
        assert!(!remaining.is_zero(), "timed out waiting for slice {key}");
        let message = tokio::time::timeout(remaining, socket.next())
            .await
            .expect("ws slice timed out")
            .unwrap()
            .unwrap();
        let value: Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
        if value["type"] == "slice" && value["key"] == key {
            return value["value"].clone();
        }
    }
}

async fn rpc_error(fixture: &Fixture, cookie: &str, method: &str, args: Value) -> Value {
    let response = fixture
        .client
        .post(format!("{}/rpc/{method}", fixture.base))
        .header("cookie", cookie)
        .json(&args)
        .send()
        .await
        .unwrap();
    assert_ne!(response.status(), StatusCode::OK, "{method} should fail");
    response.json().await.unwrap()
}

fn diag_server_answer(hit: &Hit) -> Reply {
    match hit.path.split('?').next() {
        Some("/diag/bundles") => Reply::json(500, r#"{"error":"boom"}"#),
        Some("/diag/events") => Reply::json(202, r#"{"ok":true}"#),
        Some("/tracks/boom-500") => Reply::json(500, r#"{"error":"upstream_down"}"#),
        _ => common::answer(hit),
    }
}

fn take_opened(fixture: &Fixture) -> Vec<OpenAction> {
    std::mem::take(&mut *fixture.opened.lock().unwrap())
}

#[test]
fn diag_log_writes_redacted_line_and_open_reveal_dispatch_actions() {
    run_test(|| async {
        let fixture = common::start().await;
        let cookie = fixture.login().await;
        let mut socket = fixture.socket(&cookie).await;

        let log_dir = fixture.dir.path().join("logs");
        let log_file = log_dir.join(sc_diag_app::LOG_FILE_NAME);

        let snapshot = subscribe(&mut socket, &[sc_diag_app::INFO_KEY]).await;
        let info = slice(&snapshot, sc_diag_app::INFO_KEY);
        assert_eq!(info["log_dir"], log_dir.to_string_lossy().as_ref());
        assert_eq!(info["log_file"], log_file.to_string_lossy().as_ref());
        assert_eq!(info["last_saved_file"], Value::Null);

        assert!(!log_file.exists());
        fixture.rpc(&cookie, "diag.open_log_dir", Value::Null).await;
        assert_eq!(
            take_opened(&fixture),
            vec![OpenAction::OpenDir(fs::canonicalize(&log_dir).unwrap())]
        );

        fixture.rpc(&cookie, "diag.reveal_log", Value::Null).await;
        assert!(log_file.exists());
        assert_eq!(
            take_opened(&fixture),
            vec![OpenAction::Reveal(fs::canonicalize(&log_file).unwrap())]
        );

        fs::remove_file(&log_file).unwrap();
        fixture
            .rpc(
                &cookie,
                "diag.log",
                json!({
                    "level": "warn",
                    "message": "fetch https://api.scnative.dev/tracks?session_id=secret123&token=tok999 Authorization: Bearer abcdef123456"
                }),
            )
            .await;
        let text = fs::read_to_string(&log_file).unwrap();
        assert!(text.contains("[WARN]"), "{text}");
        assert!(text.contains("https://api.scnative.dev/tracks"), "{text}");
        assert!(!text.contains("secret123"), "{text}");
        assert!(!text.contains("tok999"), "{text}");
        assert!(!text.contains("abcdef123456"), "{text}");

        fixture.rpc(&cookie, "diag.open_log_dir", Value::Null).await;
        assert_eq!(
            take_opened(&fixture),
            vec![OpenAction::Reveal(fs::canonicalize(&log_file).unwrap())]
        );

        fs::remove_dir_all(&log_dir).unwrap();
        fixture.rpc(&cookie, "diag.open_log_dir", Value::Null).await;
        assert!(log_dir.is_dir());
        assert_eq!(
            take_opened(&fixture),
            vec![OpenAction::OpenDir(fs::canonicalize(&log_dir).unwrap())]
        );

        drop(socket);
        let Fixture { host, dir, .. } = fixture;
        drop(host);
        vec![dir]
    });
}

#[test]
fn send_report_fallback_updates_slice_and_reveals_only_saved_file() {
    run_test(|| async {
        let downloads = tempfile::tempdir().unwrap();
        let downloads_path = downloads.path().to_path_buf();
        let server = Server::start(diag_server_answer).await;
        let status = Server::closed().await;
        let api_base = server.base.clone();
        let fixture = common::start_custom(
            |_| {},
            move |setup| {
                setup.api = endpoints(&api_base, &api_base, &status);
                setup.diag.downloads_dir = Some(downloads_path);
            },
        )
        .await;
        let cookie = fixture.login().await;
        let mut socket = fixture.socket(&cookie).await;

        let snapshot = subscribe(&mut socket, &[sc_diag_app::INFO_KEY]).await;
        assert_eq!(
            slice(&snapshot, sc_diag_app::INFO_KEY)["last_saved_file"],
            Value::Null
        );

        let missing = rpc_error(&fixture, &cookie, "diag.reveal_report", Value::Null).await;
        assert_eq!(missing["code"], scd_diag::NO_REPORT_CODE);
        assert!(take_opened(&fixture).is_empty());

        let reply = fixture
            .rpc(&cookie, "diag.send_report", json!({ "trigger": "manual" }))
            .await;
        assert_eq!(reply["kind"], "file");
        let saved = PathBuf::from(reply["file"].as_str().unwrap());
        assert!(saved.starts_with(downloads.path()), "{}", saved.display());
        assert!(saved.is_file());

        let raw = fs::read(&saved).unwrap();
        let bundle: Bundle = serde_json::from_slice(&raw).unwrap();
        assert_eq!(bundle.check(), Ok(()));
        assert_eq!(bundle.app.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(bundle.app.os, std::env::consts::OS);
        assert_eq!(bundle.app.arch, std::env::consts::ARCH);
        assert_eq!(bundle.app.install, "source");
        assert!(
            bundle
                .log_tail
                .iter()
                .any(|line| line.starts_with("[AUDIO] ")),
            "expected [AUDIO] snapshot line in bundle log_tail: {:?}",
            bundle.log_tail
        );

        let pushed = next_slice_within(&mut socket, sc_diag_app::INFO_KEY).await;
        assert_eq!(pushed["last_saved_file"], saved.to_string_lossy().as_ref());

        let refused = rpc_error(
            &fixture,
            &cookie,
            "opener.reveal",
            json!({ "path": saved.to_string_lossy() }),
        )
        .await;
        assert_eq!(refused["code"], "outside_roots");
        assert!(take_opened(&fixture).is_empty());

        fixture
            .rpc(&cookie, "diag.reveal_report", Value::Null)
            .await;
        assert_eq!(
            take_opened(&fixture),
            vec![OpenAction::Reveal(fs::canonicalize(&saved).unwrap())]
        );

        drop(socket);
        let Fixture { host, dir, .. } = fixture;
        drop(host);
        drop(server);
        vec![dir, downloads]
    });
}

#[test]
fn real_api_request_failure_reaches_error_ring() {
    run_test(|| async {
        let server = Server::start(diag_server_answer).await;
        let status = Server::closed().await;
        let api_base = server.base.clone();
        let fixture = common::start_custom(
            |_| {},
            move |setup| {
                setup.api = endpoints(&api_base, &api_base, &status);
            },
        )
        .await;

        let api = fixture.host.app().state::<Api>().clone();
        let result = api
            .call::<Value>(Call::get("/tracks/boom-500?token=hidden"))
            .await;
        assert!(result.is_err());

        wait_until("api request failure in error ring", async || {
            fixture.host.diag().errors_snapshot().iter().any(|entry| {
                entry.kind == ErrorKind::Request
                    && entry.context.get("service").map(String::as_str) == Some("api")
                    && entry.context.get("path").map(String::as_str) == Some("/tracks/boom-500")
            })
        })
        .await;

        let entry = fixture
            .host
            .diag()
            .errors_snapshot()
            .into_iter()
            .find(|entry| {
                entry.kind == ErrorKind::Request
                    && entry.context.get("path").map(String::as_str) == Some("/tracks/boom-500")
            })
            .unwrap();
        let trace = entry.trace.as_deref().unwrap_or_default();
        assert_eq!(trace.len(), 32);
        assert!(
            trace
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        );

        let Fixture { host, dir, .. } = fixture;
        drop(host);
        drop(server);
        vec![dir]
    });
}
