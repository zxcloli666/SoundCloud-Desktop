use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use sc_recap::RecapHandle;
use scd_host::UI_RECAP_KEY;
use serde_json::{Value, json};

fn open_window() -> Value {
    json!({
        "open": true,
        "activeYear": 2026,
        "serverTime": "2026-12-14T12:00:00Z",
        "opensAt": "2026-12-01T00:00:00Z",
        "closesAt": "2027-01-07T23:59:59Z"
    })
}

fn track_ref(id: &str, title: &str, artist: &str) -> Value {
    json!({
        "urn": format!("soundcloud:tracks:{id}"),
        "scTrackId": id,
        "title": title,
        "artistName": artist,
        "artistUrn": "soundcloud:users:10",
        "artworkUrl": "https://img/1.jpg",
        "durationMs": 180000,
        "highlight": { "startMs": 45000, "lengthMs": 20000 }
    })
}

fn recap_payload(minutes: u32) -> Value {
    let main = track_ref("1", "Nightcall", "Kavinsky");
    json!({
        "year": 2026,
        "availableYears": [2026, 2025],
        "generatedAt": "2026-12-14T12:00:00Z",
        "window": open_window(),
        "minPlaysRequired": 20,
        "ready": true,
        "totals": {
            "plays": 320,
            "listenedMs": u64::from(minutes) * 60_000,
            "minutes": minutes,
            "hours": minutes / 60,
            "days": minutes / 1440,
            "uniqueTracks": 88,
            "uniqueArtists": 26,
            "activeDays": 112,
            "avgCompletionPct": 86,
            "likesAdded": 42,
            "superlikesAdded": 3,
            "dislikesAdded": 2,
            "blockedArtistsCount": 0,
            "prevYear": { "year": 2025, "plays": 240, "minutes": 3000, "playsDeltaPct": 33, "minutesDeltaPct": 33 }
        },
        "archetype": {
            "id": "night_owl",
            "dnaCode": "NO-26-4A9F",
            "accentHue": 222,
            "traits": ["midnight_listener", "loop_devotee"]
        },
        "topTracks": [{
            "urn": "soundcloud:tracks:1",
            "scTrackId": "1",
            "title": "Nightcall",
            "artistName": "Kavinsky",
            "artistUrn": "soundcloud:users:10",
            "artworkUrl": "https://img/1.jpg",
            "durationMs": 180000,
            "plays": 45,
            "listenedMs": 12000000,
            "avgCompletionPct": 95,
            "firstPlayedAt": "2026-01-10T00:00:00Z",
            "lastPlayedAt": "2026-12-10T00:00:00Z",
            "peakDay": "2026-06-15",
            "peakDayPlays": 8,
            "highlight": { "startMs": 45000, "lengthMs": 20000 },
            "desktopSharePct": 12.5,
            "desktopTotalPlays": 360,
            "scPlayCount": 900000,
            "releaseYear": 2010,
            "genre": "Synthwave",
            "language": "en",
            "isLiked": true,
            "isSuperliked": true,
            "skipCount": 0,
            "hasVideo": true,
            "lyricLine": { "text": "there is something inside you", "timeMs": 48000, "language": "en" }
        }],
        "topArtists": [{
            "artistKey": "soundcloud:users:10",
            "canonicalId": null,
            "artistUrn": "soundcloud:users:10",
            "name": "Kavinsky",
            "avatarUrl": "https://img/a.jpg",
            "plays": 95,
            "listenedMs": 25000000,
            "uniqueTracks": 7,
            "shareOfPlaysPct": 29.7,
            "firstPlayedAt": "2026-01-10T00:00:00Z",
            "longestStreakDays": 9,
            "country": "FR",
            "monthlyListeners": 420000,
            "topTrackUrn": "soundcloud:tracks:1",
            "topTrackTitle": "Nightcall",
            "topTrackArtworkUrl": "https://img/1.jpg",
            "topTrackHighlight": { "startMs": 45000, "lengthMs": 20000 }
        }],
        "insights": {
            "dropTrap": { "track": main.clone(), "momentMs": 55000, "rewindsCount": 14 },
            "desktopCrown": { "track": main.clone(), "userPlays": 45, "totalDesktopPlays": 360, "sharePct": 12.5, "isSoleListener": false },
            "secretObsession": null,
            "untouchableTrack": null,
            "loveAtFirstPlay": null,
            "skipReflex": null,
            "longestMarathon": null,
            "bingeDay": null,
            "recordDay": null,
            "longestStreak": null,
            "firstTrackOfYear": null,
            "lastTrackOfYear": null,
            "underground": null,
            "timeMachine": null,
            "geography": null,
            "contrast3amVsDay": null
        },
        "rhythm": {
            "listenerKind": "night",
            "kindSharePct": 44,
            "peakWeekday": 5,
            "peakHour": 22,
            "byHour": vec![0; 24],
            "byWeekday": vec![0; 7],
            "heatmap7x24": vec![0; 168]
        },
        "eras": [{
            "month": 6,
            "plays": 45,
            "minutes": 200,
            "topTrack": main.clone(),
            "topArtistName": "Kavinsky",
            "topGenre": "Synthwave",
            "moodTag": "midnight_drive",
            "driftFromPrev": null
        }],
        "calendar": [{
            "date": "2026-06-15",
            "plays": 12,
            "minutes": 48,
            "topTrackUrn": "soundcloud:tracks:1",
            "topTrackTitle": "Nightcall",
            "topTrackArtist": "Kavinsky"
        }],
        "sonic": {
            "diversityScore": 68,
            "mertCoverageCount": 18,
            "axes": [{ "id": "energy", "value": 74, "source": "mert" }],
            "galaxy": [{
                "urn": "soundcloud:tracks:1",
                "scTrackId": "1",
                "title": "Nightcall",
                "artistName": "Kavinsky",
                "artworkUrl": "https://img/1.jpg",
                "x": 0.2,
                "y": -0.3,
                "clusterId": 0,
                "plays": 45,
                "highlight": { "startMs": 45000, "lengthMs": 20000 }
            }],
            "clusters": [],
            "opposites": null,
            "pivotMonth": null
        },
        "soundTwin": null,
        "quiz": {
            "topTrackChoices": [
                { "urn": "soundcloud:tracks:1", "title": "Nightcall", "artistName": "Kavinsky", "artworkUrl": "https://img/1.jpg" }
            ],
            "correctTrackUrn": "soundcloud:tracks:1",
            "topArtistChoices": [
                { "artistKey": "soundcloud:users:10", "name": "Kavinsky", "avatarUrl": "https://img/a.jpg" }
            ],
            "correctArtistKey": "soundcloud:users:10"
        },
        "badges": [{ "id": "night_owl", "tier": "gold", "value": "44%" }]
    })
}

fn recap_answer(hit: &Hit, minutes: u32) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") => return Reply::json(200, common::USER),
        ("GET", "/me/subscription") => json!({ "premium": true }),
        ("GET", "/history/recap/status") => open_window(),
        ("GET", "/history/recap") => recap_payload(minutes),
        ("POST", "/history/recap/twin-visibility") => {
            let visible = serde_json::from_str::<Value>(&hit.body)
                .ok()
                .and_then(|v| v["visible"].as_bool())
                .unwrap_or(true);
            json!({ "visible": visible })
        }
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(UI_RECAP_KEY).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(UI_RECAP_KEY).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn recap_loads_server_data_and_controls_modes_and_acts() {
    let api = Server::start(|hit| recap_answer(hit, 4000)).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;

    eventually("auth", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;
    fixture
        .rpc(&cookie, "ui.recap_mount", json!({ "mounted": true }))
        .await;

    let ready = wait_slice(&fixture, "recap ready", |v| v["status"] == "ready").await;
    assert_eq!(ready["data"]["totals"]["minutes"], 4000);
    assert_eq!(ready["window_year"], 2026);
    assert!(ready["acts"].as_array().unwrap().len() >= 6);
    assert!(ready["share_text"].as_str().unwrap().contains("NO-26-4A9F"));

    fixture
        .rpc(&cookie, "ui.recap_step", json!({ "delta": 1 }))
        .await;
    let step1 = wait_slice(&fixture, "act 1", |v| v["index"] == 1).await;
    assert_eq!(step1["acts"][1], "time_and_scale");

    fixture
        .rpc(&cookie, "ui.recap_set_mode", json!({ "mode": "explorer" }))
        .await;
    let exp = wait_slice(&fixture, "explorer", |v| v["mode"] == "explorer").await;
    assert_eq!(exp["explorer_tab"], "galaxy");

    fixture
        .rpc(
            &cookie,
            "ui.recap_set_explorer_tab",
            json!({ "tab": "timeline" }),
        )
        .await;
    wait_slice(&fixture, "timeline", |v| v["explorer_tab"] == "timeline").await;

    fixture
        .rpc(
            &cookie,
            "ui.recap_quiz_pick",
            json!({ "kind": "track", "choice": "soundcloud:tracks:1" }),
        )
        .await;
    let picked = wait_slice(&fixture, "quiz pick", |v| {
        v["quiz"]["track_pick"] == "soundcloud:tracks:1"
    })
    .await;
    assert_eq!(picked["quiz"]["track_pick"], "soundcloud:tracks:1");

    fixture
        .rpc(&cookie, "ui.recap_mark_shared", json!({ "copied": true }))
        .await;
    wait_slice(&fixture, "copied", |v| v["share_copied"] == true).await;

    fixture
        .rpc(
            &cookie,
            "ui.recap_set_twin_visibility",
            json!({ "visible": false }),
        )
        .await;
    wait_slice(&fixture, "twin hidden", |v| {
        v["data"]["twin_visible"] == false
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.recap_set_twin_visibility",
            json!({ "visible": true }),
        )
        .await;
    wait_slice(&fixture, "twin visible", |v| {
        v["data"]["twin_visible"] == true
    })
    .await;

    fixture.rpc(&cookie, "ui.recap_restart", json!(null)).await;
    let reset = wait_slice(&fixture, "reset", |v| {
        v["index"] == 0 && v["mode"] == "story"
    })
    .await;
    assert_eq!(reset["share_copied"], false);

    fixture
        .rpc(&cookie, "ui.recap_mount", json!({ "mounted": false }))
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn recap_hidden_skips_slices_and_rebuilds_once_on_show() {
    let mins = Arc::new(AtomicU32::new(4000));
    let mins_srv = mins.clone();
    let api = Server::start(move |hit| recap_answer(hit, mins_srv.load(Ordering::SeqCst))).await;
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
    eventually("auth", || {
        let s = store.clone();
        async move {
            s.get(sc_auth::SLICE_KEY)
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;
    fixture
        .rpc(&cookie, "ui.recap_mount", json!({ "mounted": true }))
        .await;
    wait_slice(&fixture, "recap ready", |v| {
        v["data"]["totals"]["minutes"] == 4000
    })
    .await;

    fixture.host.set_surface("main", false);
    eventually("hidden", || {
        let a = app.clone();
        async move { !a.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;
    let mut rx = store.bus().subscribe();
    let count_key = |rx: &mut tokio::sync::broadcast::Receiver<Change>| -> usize {
        let mut n = 0;
        while let Ok(msg) = rx.try_recv() {
            if let Change::Slice(s) = msg
                && s.key.as_ref() == UI_RECAP_KEY
            {
                n += 1;
            }
        }
        n
    };

    mins.store(5000, Ordering::SeqCst);
    let _ = app
        .state::<RecapHandle>()
        .load(&app, Some(2026), true)
        .await;
    eventually("recap updated while hidden", || {
        let s = store.clone();
        async move {
            s.get(sc_recap::SLICE_KEY)
                .is_some_and(|v| v.value["data"]["totals"]["minutes"] == 5000)
        }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert_eq!(count_key(&mut rx), 0);

    fixture.host.set_surface("main", true);
    wait_slice(&fixture, "recap caught up", |v| {
        v["data"]["totals"]["minutes"] == 5000
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert_eq!(count_key(&mut rx), 1);
}
