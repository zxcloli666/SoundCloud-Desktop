use std::time::Duration;

use serde_json::json;

use crate::files::files_dir;
use crate::probe::{ElementSample, ProbeReport, ProbeRoot};
use crate::sentinel::sentinel_path;
use crate::slices::ThemeNoticeKind;
use crate::tests::harness::{CatalogServer, TestEnv, make_theme_entry, sha256_hex};

const REV1: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const REV2: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const SVG_V1: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><circle r=\"1\"/></svg>";
const SVG_V2: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><circle r=\"2\"/></svg>";
const CSS_V1: &[u8] = b"[data-ui=\"app\"]{background:url(assets/stars.svg)}";
const CSS_V2: &[u8] = b"[data-ui=\"app\"]{background:url(assets/stars.svg);color:white}";

fn ok_sample(name: &str) -> ElementSample {
    ElementSample {
        name: name.to_owned(),
        display_none: false,
        visibility_visible: true,
        opacity: 1.0,
        pointer_events_none: false,
        visible_width: 800.0,
        visible_height: 600.0,
        zoom: Some(1.0),
        hit_inside: Some(true),
    }
}

fn ok_probe() -> ProbeReport {
    let samples = vec![
        ok_sample("html"),
        ok_sample("body"),
        ok_sample("app"),
        ok_sample("main"),
        ok_sample("player"),
        ok_sample("sidebar"),
    ];
    ProbeReport {
        root: ProbeRoot::Main,
        themed: samples.clone(),
        baseline: samples,
    }
}

fn broken_probe() -> ProbeReport {
    let mut themed = vec![
        ok_sample("html"),
        ok_sample("body"),
        ok_sample("app"),
        ok_sample("main"),
        ok_sample("player"),
        ok_sample("sidebar"),
    ];
    themed[4].display_none = true;
    ProbeReport {
        root: ProbeRoot::Main,
        themed,
        baseline: ok_probe().baseline,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn install_update_revoke_and_gc_against_local_server() {
    let server = CatalogServer::start().await;
    let hash1 = sha256_hex(b"midnight-v1");
    let hash2 = sha256_hex(b"midnight-v2");
    server.put(&format!("{REV1}/themes/midnight/theme.css"), CSS_V1);
    server.put(&format!("{REV1}/themes/midnight/assets/stars.svg"), SVG_V1);
    server.put(&format!("{REV2}/themes/midnight/theme.css"), CSS_V2);
    server.put(&format!("{REV2}/themes/midnight/assets/stars.svg"), SVG_V2);

    let entry1 = make_theme_entry("midnight", REV1, "1.0.0", CSS_V1, SVG_V1, &hash1);
    server.set_index(&json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": REV1,
        "themes": [entry1],
        "revoked": []
    }));

    let env = TestEnv::build(&server.base, None, Vec::new(), |_| {});
    env.themes.refresh(true).await.unwrap();
    assert_eq!(env.themes.catalog().themes.len(), 1);

    env.themes.activate("midnight").await.unwrap();
    let active = env.themes.active();
    assert_eq!(active.id.as_deref(), Some("midnight"));
    assert_eq!(active.version.as_deref(), Some("1.0.0"));
    assert!(
        active
            .css
            .contains(&format!("/m/theme_files/{}.svg", sha256_hex(SVG_V1)))
    );

    let entry2 = make_theme_entry("midnight", REV2, "1.1.0", CSS_V2, SVG_V2, &hash2);
    server.set_index(&json!({
        "schema": 1,
        "generated": "2026-10-18T12:00:00Z",
        "rev": REV2,
        "themes": [entry2],
        "revoked": []
    }));
    env.themes.refresh(true).await.unwrap();
    assert_eq!(env.themes.active().version.as_deref(), Some("1.1.0"));
    assert!(env.themes.installed().items["midnight"].previous.is_some());

    server.set_index(&json!({
        "schema": 1,
        "generated": "2026-10-19T12:00:00Z",
        "rev": REV2,
        "themes": [],
        "revoked": [
            { "id": "midnight", "hash": hash2 },
            { "id": "midnight", "hash": hash1 }
        ]
    }));
    env.themes.refresh(true).await.unwrap();
    assert!(env.themes.installed().items.is_empty());
    assert_eq!(env.themes.active().id, None);
    let stored_files = std::fs::read_dir(files_dir(env.dir.path()))
        .unwrap()
        .count();
    assert_eq!(stored_files, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hash_mismatch_is_rejected_and_leaves_no_file() {
    let server = CatalogServer::start().await;
    let hash1 = sha256_hex(b"tampered-v1");
    let entry1 = make_theme_entry("midnight", REV1, "1.0.0", CSS_V1, SVG_V1, &hash1);
    server.put(
        &format!("{REV1}/themes/midnight/theme.css"),
        b"[data-ui=\"app\"]{color:red}",
    );
    server.put(&format!("{REV1}/themes/midnight/assets/stars.svg"), SVG_V1);
    server.set_index(&json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": REV1,
        "themes": [entry1],
        "revoked": []
    }));

    let env = TestEnv::build(&server.base, None, Vec::new(), |_| {});
    env.themes.refresh(true).await.unwrap();
    let err = env.themes.install("midnight").await.unwrap_err();
    assert!(err.contains("hash mismatch"), "{err}");
    assert!(env.themes.installed().items.is_empty());
    assert_eq!(
        env.themes.error().last.unwrap().kind,
        ThemeNoticeKind::CheckFailed
    );
    let dir = files_dir(env.dir.path());
    assert!(!dir.exists() || std::fs::read_dir(dir).unwrap().count() == 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn try_countdown_and_revert_on_seam_clock() {
    let server = CatalogServer::start().await;
    let hash1 = sha256_hex(b"trial-v1");
    server.put(&format!("{REV1}/themes/midnight/theme.css"), CSS_V1);
    server.put(&format!("{REV1}/themes/midnight/assets/stars.svg"), SVG_V1);
    let entry1 = make_theme_entry("midnight", REV1, "1.0.0", CSS_V1, SVG_V1, &hash1);
    server.set_index(&json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": REV1,
        "themes": [entry1],
        "revoked": []
    }));

    let env = TestEnv::build(&server.base, None, Vec::new(), |_| {});
    env.themes.refresh(true).await.unwrap();
    env.themes.start_trial("midnight").await.unwrap();

    assert_eq!(
        env.themes.trial().active.as_ref().unwrap().remaining_secs,
        20
    );
    assert!(env.themes.active().trying);
    assert_eq!(env.themes.active().id.as_deref(), Some("midnight"));

    for expected in (1..20).rev() {
        env.clock.advance(Duration::from_secs(1));
        env.wait_for(|| {
            env.themes
                .trial()
                .active
                .as_ref()
                .is_some_and(|t| t.remaining_secs == expected)
        })
        .await;
    }

    env.clock.advance(Duration::from_secs(1));
    env.wait_for(|| env.themes.trial().active.is_none()).await;
    assert_eq!(env.themes.active().id, None);
    assert!(env.themes.installed().items.is_empty());

    env.themes.start_trial("midnight").await.unwrap();
    env.themes.keep_trial();
    assert!(env.themes.trial().active.is_none());
    assert_eq!(env.themes.active().id.as_deref(), Some("midnight"));
    assert!(!env.themes.active().trying);
    assert!(env.themes.installed().items.contains_key("midnight"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sentinel_boot_cases_and_probe_verdict_and_settle() {
    let hash1 = sha256_hex(b"boot-v1");
    let css_name = format!("{}.css", sha256_hex(CSS_V1));
    let svg_name = format!("{}.svg", sha256_hex(SVG_V1));
    let legacy = json!({
        "state": {
            "installed": {
                "midnight": {
                    "version": "1.0.0",
                    "hash": hash1,
                    "rev": REV1,
                    "name": "Midnight",
                    "files": { "css": css_name, "assets": { "stars.svg": svg_name } },
                    "pinned": false,
                    "installedAt": 1000,
                    "previous": null,
                    "brokenFor": null
                }
            },
            "activeId": "midnight",
            "enabled": true,
            "autoUpdate": true,
            "checkedAt": 0
        },
        "version": 1
    });

    let rt = tokio::runtime::Handle::current();
    let crashed = TestEnv::build_on(rt.clone(), "http://127.0.0.1:1", None, Vec::new(), |dir| {
        std::fs::write(dir.join("sc-themes.json"), legacy.to_string()).unwrap();
        std::fs::create_dir_all(files_dir(dir)).unwrap();
        std::fs::write(files_dir(dir).join(&css_name), CSS_V1).unwrap();
        std::fs::write(files_dir(dir).join(&svg_name), SVG_V1).unwrap();
        std::fs::write(sentinel_path(dir), format!("midnight {hash1} deadbeef")).unwrap();
    });
    assert!(!crashed.themes.installed().enabled);
    assert_eq!(crashed.themes.active().id, None);
    assert!(!sentinel_path(crashed.dir.path()).exists());
    assert_eq!(
        crashed.themes.error().last.unwrap().kind,
        ThemeNoticeKind::CrashOff
    );
    drop(crashed);

    let reloaded = TestEnv::build_on(rt.clone(), "http://127.0.0.1:1", None, Vec::new(), |dir| {
        std::fs::write(dir.join("sc-themes.json"), legacy.to_string()).unwrap();
        std::fs::create_dir_all(files_dir(dir)).unwrap();
        std::fs::write(files_dir(dir).join(&css_name), CSS_V1).unwrap();
        std::fs::write(files_dir(dir).join(&svg_name), SVG_V1).unwrap();
        std::fs::write(
            sentinel_path(dir),
            format!("midnight {hash1} deadbeef reload"),
        )
        .unwrap();
    });
    assert!(reloaded.themes.installed().enabled);
    assert_eq!(reloaded.themes.active().id.as_deref(), Some("midnight"));
    assert!(reloaded.themes.active().verifying);
    assert!(sentinel_path(reloaded.dir.path()).exists());

    let verdict = reloaded.themes.submit_probe(&ok_probe());
    assert!(verdict.ok);
    assert!(!verdict.reverted);

    reloaded.clock.advance(Duration::from_secs(8));
    reloaded
        .wait_for(|| !reloaded.themes.active().verifying)
        .await;
    assert!(!sentinel_path(reloaded.dir.path()).exists());
    drop(reloaded);

    let fail_env = TestEnv::build_on(rt, "http://127.0.0.1:1", None, Vec::new(), |dir| {
        std::fs::write(dir.join("sc-themes.json"), legacy.to_string()).unwrap();
        std::fs::create_dir_all(files_dir(dir)).unwrap();
        std::fs::write(files_dir(dir).join(&css_name), CSS_V1).unwrap();
        std::fs::write(files_dir(dir).join(&svg_name), SVG_V1).unwrap();
    });
    let bad = fail_env.themes.submit_probe(&broken_probe());
    assert!(!bad.ok);
    assert!(bad.reverted);
    assert!(bad.failed.contains(&"player:display".to_owned()));
    assert!(!fail_env.themes.installed().enabled);
    assert_eq!(fail_env.themes.active().id, None);
    assert_eq!(
        fail_env.themes.error().last.unwrap().kind,
        ThemeNoticeKind::BreaksUi
    );
}
