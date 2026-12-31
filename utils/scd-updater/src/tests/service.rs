use std::time::Duration;

use crate::mirror::mirrored;
use crate::testing::TestKey;
use crate::tests::harness::{
    ARTIFACT, Harness, Options, WAIT, builder, bundle, publish, ready_to_install,
};
use crate::tests::server::{Reply, Server};
use crate::{InstallKind, Launch, Step, UpdateError, UpdatePhase, UpdaterConfig, register};

#[tokio::test]
async fn check_reads_the_mirror_when_github_fails() {
    let harness = ready_to_install(Options::default(), Reply::Body(ARTIFACT.to_vec())).await;
    let status = harness.handle.status();
    let release = status.release.unwrap();
    assert_eq!(release.version, "9.2.0");
    assert_eq!(release.notes.as_deref(), Some("en notes"));
    assert_eq!(release.title.as_deref(), Some("SoundCloud 9.2.0"));
    assert_eq!(release.date.as_deref(), Some("2026-11-30T10:00:00Z"));
    assert!(release.manual.page.unwrap().contains("/x-target/"));
    assert!(status.prompt);
    assert!(status.checked_at.is_some());
    assert!(status.info.self_update);
    assert_eq!(harness.server.hits("/github/latest.json"), 1);
    assert_eq!(harness.server.hits("/mirror/latest.json"), 1);
}

#[tokio::test]
async fn same_or_older_version_is_not_an_update() {
    for version in ["9.1.0", "9.0.9", "9.1.0-rc.1"] {
        let server = Server::start().await;
        let harness = Harness::boot(server, Options::default()).await;
        publish(
            &harness.server,
            &harness.key,
            version,
            Reply::Body(ARTIFACT.to_vec()),
        );
        let status = harness.call("updater.check").await.unwrap();
        assert_eq!(status.phase, UpdatePhase::Idle, "{version}");
        assert!(status.release.is_none());
        assert!(harness.call("updater.install").await.is_err());
    }
}

#[tokio::test]
async fn package_installs_get_manual_steps() {
    let server = Server::start().await;
    let harness = Harness::boot(
        server,
        Options {
            kind: InstallKind::Deb,
            ..Options::default()
        },
    )
    .await;
    publish(
        &harness.server,
        &harness.key,
        "9.2.0",
        Reply::Body(ARTIFACT.to_vec()),
    );
    let status = harness.call("updater.check").await.unwrap();
    assert_eq!(status.phase, UpdatePhase::Manual);
    assert!(!status.info.self_update);
    let manual = status.release.unwrap().manual;
    assert_eq!(manual.hint, "update.hintDeb");
    let error = harness.call("updater.install").await.unwrap_err();
    assert_eq!(error.code, "not_available");
}

#[tokio::test]
async fn unsigned_builds_never_self_update() {
    let server = Server::start().await;
    let harness = Harness::boot(
        server,
        Options {
            pubkey: false,
            ..Options::default()
        },
    )
    .await;
    publish(
        &harness.server,
        &harness.key,
        "9.2.0",
        Reply::Body(ARTIFACT.to_vec()),
    );
    let status = harness.call("updater.check").await.unwrap();
    assert_eq!(status.phase, UpdatePhase::Manual);
    assert!(harness.call("updater.install").await.is_err());
}

#[tokio::test]
async fn unreachable_or_broken_manifest_is_an_error() {
    let server = Server::start().await;
    let harness = Harness::boot(server, Options::default()).await;
    let status = harness.call("updater.check").await.unwrap();
    assert_eq!(
        status.phase,
        UpdatePhase::Error {
            kind: UpdateError::Network
        }
    );
    harness.server.serve(
        "/mirror/latest.json",
        Reply::Body(b"{\"version\":\"9.2.0\"}".to_vec()),
    );
    let status = harness.call("updater.check").await.unwrap();
    assert_eq!(
        status.phase,
        UpdatePhase::Error {
            kind: UpdateError::Manifest
        }
    );
}

#[tokio::test]
async fn install_downloads_verifies_swaps_and_relaunches() {
    let harness = ready_to_install(Options::default(), Reply::Body(ARTIFACT.to_vec())).await;
    let mut ready = harness.handle.ready();
    let started = harness.call("updater.install").await.unwrap();
    assert!(matches!(started.phase, UpdatePhase::Downloading { .. }));
    let status = harness
        .until(|phase| matches!(phase, UpdatePhase::Ready | UpdatePhase::Error { .. }))
        .await;
    assert_eq!(status.phase, UpdatePhase::Ready);
    tokio::time::timeout(WAIT, ready.wait_for(|ready| *ready))
        .await
        .unwrap()
        .unwrap();
    let installed = harness.runner.installed.lock().unwrap().clone();
    assert_eq!(installed.len(), 1);
    let (Step::MacApp { bundle: target, .. }, bytes) = &installed[0] else {
        panic!("not a bundle step")
    };
    assert_eq!(target, &bundle(harness.dir.path()));
    assert_eq!(bytes, ARTIFACT);
    assert!(harness.parts().is_empty());
    assert_eq!(harness.server.hits("/files/app.tar.gz"), 1);
    let mirror = mirrored("", &harness.server.url("/files/app.tar.gz"));
    assert_eq!(harness.server.hits(&mirror), 1);
    harness.handle.relaunch().unwrap();
    let launched = harness.runner.launched.lock().unwrap().clone();
    assert_eq!(
        launched,
        [Launch {
            program: bundle(harness.dir.path()).join("Contents/MacOS/soundcloud-desktop"),
            args: vec!["--minimized".to_owned()],
            env: Vec::new(),
        }]
    );
    assert!(harness.call("updater.check").await.unwrap().phase == UpdatePhase::Ready);
}

#[tokio::test]
async fn tampered_download_is_never_installed() {
    let harness = ready_to_install(Options::default(), Reply::Body(b"evil archive".to_vec())).await;
    harness.call("updater.install").await.unwrap();
    let status = harness
        .until(|phase| matches!(phase, UpdatePhase::Ready | UpdatePhase::Error { .. }))
        .await;
    assert_eq!(
        status.phase,
        UpdatePhase::Error {
            kind: UpdateError::Signature
        }
    );
    assert!(status.release.is_some());
    assert!(harness.runner.installed.lock().unwrap().is_empty());
    assert!(harness.parts().is_empty());
    assert!(!*harness.handle.ready().borrow());
}

#[tokio::test]
async fn failed_install_reports_and_cleans_up() {
    let options = Options {
        fail: true,
        ..Options::default()
    };
    let harness = ready_to_install(options, Reply::Body(ARTIFACT.to_vec())).await;
    harness.call("updater.install").await.unwrap();
    let status = harness
        .until(|phase| matches!(phase, UpdatePhase::Ready | UpdatePhase::Error { .. }))
        .await;
    assert_eq!(
        status.phase,
        UpdatePhase::Error {
            kind: UpdateError::Install
        }
    );
    assert_eq!(harness.runner.installed.lock().unwrap().len(), 1);
    assert!(harness.parts().is_empty());
    let again = harness.call("updater.install").await.unwrap();
    assert!(matches!(again.phase, UpdatePhase::Downloading { .. }));
}

#[tokio::test]
async fn cancel_returns_to_available_without_leftovers() {
    let stall = Reply::Stall {
        sent: vec![0; 1024 * 1024],
        total: 16 * 1024 * 1024,
    };
    let harness = ready_to_install(Options::default(), stall).await;
    harness.call("updater.install").await.unwrap();
    harness
        .until(|phase| matches!(phase, UpdatePhase::Downloading { done, .. } if *done > 0))
        .await;
    harness.call("updater.cancel").await.unwrap();
    let status = harness
        .until(|phase| !matches!(phase, UpdatePhase::Downloading { .. }))
        .await;
    assert_eq!(status.phase, UpdatePhase::Available);
    assert!(harness.runner.installed.lock().unwrap().is_empty());
    assert!(harness.parts().is_empty());
}

#[tokio::test]
async fn background_check_runs_on_start_and_respects_dismiss() {
    let server = Server::start().await;
    let key = TestKey::new(9);
    publish(&server, &key, "9.2.0", Reply::Body(ARTIFACT.to_vec()));
    let options = Options {
        every: Some(Duration::from_secs(3600)),
        ..Options::default()
    };
    let harness = Harness::boot(server, options).await;
    let status = harness
        .until(|phase| *phase == UpdatePhase::Available)
        .await;
    assert!(status.prompt);
    assert!(!harness.call("updater.dismiss").await.unwrap().prompt);
    assert!(!harness.handle.check_now(false).await.prompt);
    assert!(harness.call("updater.open").await.unwrap().prompt);
    assert!(!harness.call("updater.dismiss").await.unwrap().prompt);
    assert!(harness.call("updater.check").await.unwrap().prompt);

    let skipped = harness.call("update.skip_version").await.unwrap();
    assert!(!skipped.prompt);
    assert_eq!(skipped.skipped_version.as_deref(), Some("9.2.0"));
    assert!(!harness.handle.check_now(false).await.prompt);
}

#[tokio::test]
async fn force_manifest_prompts_even_when_version_was_skipped() {
    let server = Server::start().await;
    let harness = Harness::boot(server, Options::default()).await;
    let file = harness.server.url("/files/app.tar.gz");
    let platform = crate::manifest::targets(
        crate::manifest::updater_os(),
        crate::manifest::updater_arch(),
        InstallKind::MacApp,
    )[0]
    .clone();
    let entry = serde_json::json!({
        "url": mirrored(&harness.server.base, &file),
        "signature": harness.key.sign(ARTIFACT, "timestamp:1764496800\tfile:soundcloud-desktop.app.tar.gz\tversion:9.3.0"),
    });
    let manifest = serde_json::json!({
        "version": "9.3.0",
        "force": true,
        "pub_date": "2026-11-30T10:00:00Z",
        "platforms": { platform: entry },
    });
    harness.server.serve(
        "/github/latest.json",
        Reply::Body(serde_json::to_vec(&manifest).unwrap()),
    );
    harness
        .server
        .serve("/files/app.tar.gz", Reply::Body(ARTIFACT.to_vec()));
    let _ = harness.handle.skip_version(Some("9.3.0".to_owned()));
    let status = harness.handle.check_now(false).await;
    assert!(status.prompt);
    assert!(status.release.as_ref().is_some_and(|r| r.force));
}

#[tokio::test]
async fn stale_parts_are_swept_on_start() {
    let server = Server::start().await;
    let dir = tempfile::tempdir().unwrap();
    let parts = dir.path().join("cache/updater");
    std::fs::create_dir_all(&parts).unwrap();
    std::fs::write(parts.join("update-old.part"), b"x").unwrap();
    let (mut builder, settings, net) = builder(dir.path());
    let mut updater = UpdaterConfig::disabled();
    updater.manifests = vec![server.url("/none")];
    let handle = register(&mut builder, updater, net, settings);
    assert!(std::fs::read_dir(&parts).unwrap().next().is_none());
    assert!(!handle.status().info.self_update);
}

#[tokio::test]
async fn a_dropped_check_still_settles() {
    let server = Server::start().await;
    let harness = Harness::boot(server, Options::default()).await;
    publish(
        &harness.server,
        &harness.key,
        "9.2.0",
        Reply::Body(ARTIFACT.to_vec()),
    );
    let check = harness.handle.check();
    assert!(futures_util::FutureExt::now_or_never(check).is_none());
    let status = harness
        .until(|phase| *phase == UpdatePhase::Available)
        .await;
    assert!(status.release.is_some());
}
