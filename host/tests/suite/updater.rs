use crate::common;

use std::ffi::OsString;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use sc_api::testing::{Reply, Server};
use scd_instance::Acquire;
use scd_tray::TrayShellEvent;
use scd_updater::testing::{RecordingRunner, TestKey};
use scd_updater::{InstallKind, Launch, Step, UpdatePhase, UpdaterConfig};
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;

const ARTIFACT: &str = "signed app archive";
const EXE: &str = "SoundCloud.app/Contents/MacOS/soundcloud-desktop";

async fn release_server(key: &TestKey) -> Server {
    let base = Arc::new(OnceLock::<String>::new());
    let known = base.clone();
    let signature = key.sign(
        ARTIFACT.as_bytes(),
        "timestamp:1764496800\tfile:app.tar.gz\tversion:99.0.0",
    );
    let server = Server::start(move |hit| match hit.path.as_str() {
        "/latest.json" => {
            let url = format!("{}/app.tar.gz", known.get().unwrap());
            let manifest = json!({ "version": "99.0.0", "url": url, "signature": signature });
            Reply::json(200, &manifest.to_string())
        }
        "/app.tar.gz" => Reply::json(200, ARTIFACT),
        _ => Reply::json(404, ""),
    })
    .await;
    base.set(server.base.clone()).unwrap();
    server
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn installed_update_frees_the_lock_relaunches_and_quits() {
    let key = TestKey::new(5);
    let server = release_server(&key).await;
    let runner = Arc::new(RecordingRunner::default());
    let manifest = format!("{}/latest.json", server.base);
    let pubkey = key.pubkey();
    let recorder = runner.clone();
    let fixture = common::start_custom(
        |_| {},
        |setup| {
            setup
                .boot
                .saved_env
                .insert_original("WEBKIT_DISABLE_DMABUF_RENDERER", None);
            setup.boot.saved_env.insert_original(
                "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
                Some(OsString::from("--custom")),
            );
            setup.updater = UpdaterConfig {
                manifests: vec![manifest],
                pubkey: Some(pubkey),
                kind: Some(InstallKind::MacApp),
                exe: Some(setup.data_dir.join(EXE)),
                args: vec!["/app".to_owned(), "--minimized".to_owned()],
                runner: recorder,
                ..UpdaterConfig::disabled()
            };
        },
    )
    .await;
    let data_dir = fixture.dir.path().to_path_buf();
    let mut events = fixture.host.tray_events();
    let cookie = fixture.login().await;

    let checked = fixture.rpc(&cookie, "updater.check", Value::Null).await;
    assert_eq!(checked["phase"]["name"], "available", "{checked}");
    assert_eq!(checked["release"]["version"], "99.0.0");
    assert_eq!(checked["info"]["self_update"], true);
    let started = fixture.rpc(&cookie, "updater.install", Value::Null).await;
    assert_eq!(started["phase"]["name"], "downloading", "{started}");

    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match events.recv().await {
                Ok(TrayShellEvent::Quit) => return,
                Err(RecvError::Closed) => panic!("tray events closed"),
                _ => {}
            }
        }
    })
    .await
    .expect("quit after the update");

    assert_eq!(fixture.host.updater().status().phase, UpdatePhase::Ready);
    let installed = runner.installed.lock().unwrap().clone();
    assert_eq!(installed.len(), 1);
    let (Step::MacApp { bundle, .. }, bytes) = &installed[0] else {
        panic!("not a bundle step: {installed:?}");
    };
    assert_eq!(bundle, &data_dir.join("SoundCloud.app"));
    assert_eq!(bytes, ARTIFACT.as_bytes());
    assert_eq!(
        runner.launched.lock().unwrap().as_slice(),
        [Launch {
            program: data_dir.join(EXE),
            args: vec!["--minimized".to_owned()],
            env: vec![
                ("WEBKIT_DISABLE_DMABUF_RENDERER".to_owned(), None),
                (
                    "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS".to_owned(),
                    Some(OsString::from("--custom")),
                ),
            ],
        }]
    );
    assert!(matches!(
        scd_instance::acquire(&data_dir, &[]).unwrap(),
        Acquire::Primary(_)
    ));
}
