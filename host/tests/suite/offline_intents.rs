use crate::common;
use crate::offline_support::sample_track;

use std::time::Duration;

use common::{Fixture, eventually};
use sc_api::testing::{Gate, Hit, Reply, Server, endpoints};
use sc_cache::Cache;
use serde_json::json;

fn assert_intent_lifecycle(urn: &str) {
    scd_host::clear_offline_download_intent(urn);
    assert!(!scd_host::is_offline_download_intent(urn));
    scd_host::mark_offline_download_intent(urn);
    assert!(scd_host::is_offline_download_intent(urn));
    scd_host::mark_offline_download_intent(urn);
    assert!(scd_host::is_offline_download_intent(urn));
    scd_host::clear_offline_download_intent(urn);
    assert!(!scd_host::is_offline_download_intent(urn));
    scd_host::clear_offline_download_intent(urn);
    assert!(!scd_host::is_offline_download_intent(urn));
}

#[test]
fn offline_intent_markers_are_idempotent_and_clearable() {
    assert_intent_lifecycle("soundcloud:tracks:intent-marker");
    assert_intent_lifecycle("local:track:intent-marker");
}

async fn mount_liked_track(fixture: &Fixture, cookie: &str, id: i64) -> String {
    let cache = fixture.host.app().state::<Cache>().clone();
    let track = sample_track(id, "Intent Track", "Nova", 200_000);
    let urn = track.urn.clone();
    cache.offline_remember_liked(vec![track], true, false);
    cache.refresh_saved();
    fixture
        .rpc(cookie, "ui.offline_mount", json!({ "active": true }))
        .await;
    eventually("offline inventory loaded", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get("ui.offline_head")
                .is_some_and(|slice| slice.value["loading"] == false)
        }
    })
    .await;
    urn
}

async fn failing_audio_fixture() -> (Fixture, Gate) {
    let gate = Gate::closed();
    let held = gate.clone();
    let api = Server::start(move |hit: &Hit| match hit.path.split('?').next() {
        Some("/tracks/9301/stream") => common::answer(hit).until(&held),
        Some("/audio/1") => Reply::json(404, "{}"),
        _ => common::answer(hit),
    })
    .await;
    let status = Server::closed().await;
    let base = api.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.api = endpoints(&base, &base, &status);
            setup.bases = common::bases(&base);
        },
    )
    .await;
    (fixture, gate)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn offline_download_marks_intent_and_leaves_cleanup_to_the_shell() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let urn = mount_liked_track(&fixture, &cookie, 9101).await;
    let cache = fixture.host.app().state::<Cache>().clone();
    assert!(!scd_host::is_offline_download_intent(&urn));

    let saved = fixture
        .rpc(&cookie, "ui.offline_download_track", json!({ "urn": urn }))
        .await;
    assert_eq!(saved, json!(null));
    assert!(cache.is_pinned(&urn));
    assert!(scd_host::is_offline_download_intent(&urn));
    scd_host::clear_offline_download_intent(&urn);
    assert!(!scd_host::is_offline_download_intent(&urn));

    let again = fixture
        .rpc(&cookie, "ui.offline_download_track", json!({ "urn": urn }))
        .await;
    assert_eq!(again, json!(null));
    assert!(
        !scd_host::is_offline_download_intent(&urn),
        "already saved tracks do not start a new Android download intent"
    );

    let refetched = fixture
        .rpc(&cookie, "ui.offline_refetch_track", json!({ "urn": urn }))
        .await;
    assert_eq!(refetched, json!(null));
    assert!(scd_host::is_offline_download_intent(&urn));
    scd_host::clear_offline_download_intent(&urn);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn offline_toggle_marks_new_downloads_and_clears_on_untoggle() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let urn = mount_liked_track(&fixture, &cookie, 9201).await;
    assert!(!scd_host::is_offline_download_intent(&urn));

    let saved = fixture
        .rpc(&cookie, "ui.offline_toggle_track", json!({ "urn": urn }))
        .await;
    assert_eq!(saved, json!(true));
    assert!(scd_host::is_offline_download_intent(&urn));
    scd_host::clear_offline_download_intent(&urn);

    let removed = fixture
        .rpc(&cookie, "ui.offline_toggle_track", json!({ "urn": urn }))
        .await;
    assert_eq!(removed, json!(false));
    assert!(!scd_host::is_offline_download_intent(&urn));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn failed_offline_download_clears_its_intent_after_the_request_errors() {
    let (fixture, gate) = failing_audio_fixture().await;
    let cookie = fixture.login().await;
    let urn = mount_liked_track(&fixture, &cookie, 9301).await;
    scd_host::clear_offline_download_intent(&urn);

    let base = fixture.base.clone();
    let client = fixture.client.clone();
    let request_urn = urn.clone();
    let request = tokio::spawn(async move {
        let response = client
            .post(format!("{base}/rpc/ui.offline_download_track"))
            .header("cookie", cookie)
            .json(&json!({ "urn": request_urn }))
            .send()
            .await
            .unwrap();
        response.status()
    });

    eventually(
        "download intent is marked while the request is in flight",
        || {
            let urn = urn.clone();
            async move { scd_host::is_offline_download_intent(&urn) }
        },
    )
    .await;
    gate.open();
    tokio::time::timeout(Duration::from_secs(10), request)
        .await
        .expect("download rpc should finish")
        .expect("download request task should not panic");
    eventually("failed download removes the intent", || {
        let urn = urn.clone();
        async move { !scd_host::is_offline_download_intent(&urn) }
    })
    .await;
    assert!(!fixture.host.app().state::<Cache>().is_pinned(&urn));
}
