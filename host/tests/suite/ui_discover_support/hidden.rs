use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use sc_api::testing::{Server, endpoints};
use sc_app::Change;
use sc_library::{Library, ListKey};
use scd_host::{
    UI_DISCOVER_ATLAS_KEY, UI_DISCOVER_CATALOG_KEY, UI_DISCOVER_FEATURED_KEY,
    UI_DISCOVER_STATIONS_KEY, UI_DISCOVER_TERRITORY_KEY,
};
use serde_json::json;

use super::{discover_answer_rev, track};
use crate::common;

pub async fn assert_discover_hidden_gating() {
    let rev = Arc::new(AtomicUsize::new(0));
    let r_srv = rev.clone();
    let api =
        Server::start(move |hit| discover_answer_rev(hit, r_srv.load(Ordering::SeqCst))).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let store = app.store().clone();
    common::eventually("auth", || {
        let s = store.clone();
        async move {
            s.get(sc_auth::SLICE_KEY)
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;
    fixture
        .rpc(&cookie, "ui.discover_mount", json!({ "mounted": true }))
        .await;
    common::eventually("discover loaded", || {
        let s = store.clone();
        async move {
            s.get(UI_DISCOVER_ATLAS_KEY).is_some_and(|v| {
                v.value["artists_count"] == 1200 && v.value["can_play_wave"] == true
            }) && s
                .get(UI_DISCOVER_TERRITORY_KEY)
                .is_some_and(|v| v.value["items"].as_array().is_some_and(|a| !a.is_empty()))
                && s.get(UI_DISCOVER_FEATURED_KEY)
                    .is_some_and(|v| v.value["item"]["title"] == "Glass Meridian")
                && s.get(UI_DISCOVER_STATIONS_KEY)
                    .is_some_and(|v| v.value["tracks"].as_array().is_some_and(|a| !a.is_empty()))
                && s.get(UI_DISCOVER_CATALOG_KEY).is_some_and(|v| {
                    v.value["tags"].as_array().is_some_and(|a| !a.is_empty())
                        && v.value["feed"]["today"]["items"]
                            .as_array()
                            .is_some_and(|a| !a.is_empty())
                })
        }
    })
    .await;

    fixture.host.set_surface("main", false);
    common::eventually("hidden", || {
        let a = app.clone();
        async move { !a.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;

    let keys = [
        UI_DISCOVER_ATLAS_KEY,
        UI_DISCOVER_TERRITORY_KEY,
        UI_DISCOVER_FEATURED_KEY,
        UI_DISCOVER_STATIONS_KEY,
        UI_DISCOVER_CATALOG_KEY,
    ];
    let mut rx = store.bus().subscribe();
    let drain = |rx: &mut tokio::sync::broadcast::Receiver<Change>| -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        while let Ok(msg) = rx.try_recv() {
            if let Change::Slice(s) = msg {
                *counts.entry(s.key.to_string()).or_insert(0) += 1;
            }
        }
        counts
    };

    rev.store(2, Ordering::SeqCst);
    let lib = app.state::<Library>();
    let feed_key = ListKey::DiscoverAlbumFeed { kind: None };
    lib.refresh(&ListKey::DiscoverSummary);
    lib.refresh(&ListKey::DiscoverFeed);
    lib.refresh(&ListKey::Featured);
    lib.refresh(&ListKey::HomeWave);
    lib.refresh(&feed_key);
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": track(301, "Amb 1 v2", "Ambient", false), "queue": [] }),
        )
        .await;
    common::eventually("underlying updated while hidden", || {
        let s = store.clone();
        let ffk = feed_key.family_key();
        async move {
            s.get(&ListKey::DiscoverSummary.family_key())
                .is_some_and(|v| v.value["page"]["summary"]["artists_count"] == 1202)
                && s.get("track:soundcloud:tracks:301")
                    .is_some_and(|v| v.value["title"] == "Amb 1 v2")
                && s.get("track:soundcloud:tracks:101")
                    .is_some_and(|v| v.value["title"] == "Glass Meridian v2")
                && s.get("track:soundcloud:tracks:211")
                    .is_some_and(|v| v.value["title"] == "Fresh 1 v2")
                && s.get(&ffk).is_some_and(|v| {
                    v.value["page"]["feed"]["today"]["items"][0]["title"] == "Afterlight 04 v2"
                })
                && s.get(sc_player::NOW_KEY)
                    .is_some_and(|v| v.value["track"] == "soundcloud:tracks:301")
        }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    let hidden_counts = drain(&mut rx);
    for k in keys {
        assert_eq!(
            hidden_counts.get(k).copied().unwrap_or(0),
            0,
            "{k} published while hidden"
        );
    }

    fixture.host.set_surface("main", true);
    common::eventually("discover caught up on show", || {
        let s = store.clone();
        async move {
            s.get(UI_DISCOVER_ATLAS_KEY)
                .is_some_and(|v| v.value["artists_count"] == 1202)
                && s.get(UI_DISCOVER_TERRITORY_KEY)
                    .is_some_and(|v| v.value["items"][0]["title"] == "Amb 1 v2")
                && s.get(UI_DISCOVER_FEATURED_KEY)
                    .is_some_and(|v| v.value["item"]["title"] == "Glass Meridian v2")
                && s.get(UI_DISCOVER_STATIONS_KEY)
                    .is_some_and(|v| v.value["tracks"][0]["title"] == "Fresh 1 v2")
                && s.get(UI_DISCOVER_CATALOG_KEY).is_some_and(|v| {
                    v.value["feed"]["today"]["items"][0]["title"] == "Afterlight 04 v2"
                })
        }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    let show_counts = drain(&mut rx);
    for k in keys {
        assert_eq!(
            show_counts.get(k).copied().unwrap_or(0),
            1,
            "{k} did not publish once on show"
        );
    }
}
