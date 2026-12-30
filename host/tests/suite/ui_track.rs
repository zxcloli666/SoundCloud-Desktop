use crate::common;
use crate::ui_track_support;

use std::sync::{Arc, Mutex};

use sc_api::testing::{Server, endpoints};
use scd_host::{
    UI_TOASTS_KEY, UI_TRACK_COMMENTS_KEY, UI_TRACK_HERO_KEY, UI_TRACK_LIKE_KEY, UI_TRACK_LINER_KEY,
    UI_TRACK_LYRICS_KEY, UI_TRACK_PLAY_KEY, UI_TRACK_SIMILAR_KEY, UI_TRACK_SLEEVE_KEY,
    UI_TRACK_WAVEFORM_KEY,
};
use serde_json::{Value, json};
use ui_track_support::{ServerState, handler, wait_slice};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn track_page_slices_actions_comments_lyrics_similar_and_stale_edit() {
    let state = Arc::new(Mutex::new(ServerState {
        stale_after_put: true,
        title: "Midnight Signal".into(),
        sharing: "public".into(),
        posted: Vec::new(),
    }));
    let api = Server::start(handler(state.clone())).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
        setup.images_upstream = api_base.clone();
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, "auth validated", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;
    fixture
        .rpc(&cookie, "link.mobile_refresh", json!(null))
        .await;

    fixture
        .rpc(
            &cookie,
            "ui.track_mount",
            json!({ "urn": "soundcloud:tracks:701" }),
        )
        .await;

    let hero = wait_slice(&fixture, "track hero loaded", UI_TRACK_HERO_KEY, |v| {
        v["loaded"] == true
    })
    .await;
    assert_eq!(hero["title"], "Midnight Signal");
    assert_eq!(hero["is_owner"], true);
    assert_eq!(hero["tags"], json!(["night drive", "synthwave", "retro"]));

    let liner = wait_slice(&fixture, "liner notes", UI_TRACK_LINER_KEY, |v| {
        v["plays"] == 42_100
    })
    .await;
    assert_eq!(liner["reposts"], 320);

    wait_slice(
        &fixture,
        "waveform bars and moments",
        UI_TRACK_WAVEFORM_KEY,
        |v| {
            v["bars"].as_array().is_some_and(|a| a.len() == 96)
                && v["moment_marks"].as_array().is_some_and(|a| !a.is_empty())
        },
    )
    .await;

    let comments = wait_slice(&fixture, "comments loaded", UI_TRACK_COMMENTS_KEY, |v| {
        v["items"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(comments["has_more"], true);

    fixture
        .rpc(&cookie, "ui.track_comments_more", json!(null))
        .await;
    wait_slice(&fixture, "comments paged", UI_TRACK_COMMENTS_KEY, |v| {
        v["items"].as_array().is_some_and(|a| a.len() == 3) && v["has_more"] == false
    })
    .await;

    let mut bus = fixture.host.app().store().bus().subscribe();
    fixture
        .rpc(
            &cookie,
            "ui.track_post_comment",
            json!({ "body": "Fresh reply", "at_playback": true }),
        )
        .await;
    let after_post = wait_slice(&fixture, "comment posted", UI_TRACK_COMMENTS_KEY, |v| {
        v["posting"] == false
            && v["items"]
                .as_array()
                .is_some_and(|a| a.first().is_some_and(|c| c["body"] == "Fresh reply"))
    })
    .await;
    assert_eq!(after_post["items"][0]["timestamp_ms"], Value::Null);
    let liner_after = fixture.host.app().store().get(UI_TRACK_LINER_KEY).unwrap();
    assert_eq!(liner_after.value["comments"], 3);
    let mut liner_pushes = 0usize;
    let mut comments_pushes = Vec::new();
    while let Ok(msg) = bus.try_recv() {
        if let sc_app::Change::Slice(ch) = msg {
            if ch.key.as_ref() == UI_TRACK_LINER_KEY {
                liner_pushes += 1;
            } else if ch.key.as_ref() == UI_TRACK_COMMENTS_KEY {
                comments_pushes.push((
                    ch.value["posting"].clone(),
                    ch.value["total_count"].clone(),
                    ch.value["items"][0]["urn"].clone(),
                    ch.value["items"][0]["age_label"].clone(),
                ));
            }
        }
    }
    assert_eq!(liner_pushes, 1);
    assert!(
        comments_pushes.len() <= 2,
        "comments_pushes={comments_pushes:?}"
    );

    fixture
        .rpc(
            &cookie,
            "ui.track_delete_comment",
            json!({ "comment": "soundcloud:comments:1" }),
        )
        .await;
    wait_slice(&fixture, "undo toast shown", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|a| {
            a.iter()
                .any(|t| t["undo_comment"] == "soundcloud:comments:1")
        })
    })
    .await;
    fixture
        .rpc(
            &cookie,
            "library.comment_undo_delete",
            json!({ "comment": "soundcloud:comments:1" }),
        )
        .await;
    wait_slice(&fixture, "comment restored", UI_TRACK_COMMENTS_KEY, |v| {
        v["items"]
            .as_array()
            .is_some_and(|a| a.iter().any(|c| c["urn"] == "soundcloud:comments:1"))
    })
    .await;

    fixture
        .rpc(&cookie, "ui.track_toggle_like", json!(null))
        .await;
    let liked = wait_slice(&fixture, "track liked", UI_TRACK_LIKE_KEY, |v| {
        v["liked"] == true
    })
    .await;
    assert_eq!(liked["likes_count"], 2_101);

    fixture
        .rpc(&cookie, "ui.track_seek", json!({ "seconds": 18.0 }))
        .await;
    wait_slice(
        &fixture,
        "track playing after seek",
        UI_TRACK_PLAY_KEY,
        |v| v["is_current"] == true && v["is_playing"] == true,
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.track_set_lyrics_open",
            json!({ "open": true, "tab": "lyrics" }),
        )
        .await;
    wait_slice(&fixture, "lyrics open", UI_TRACK_LYRICS_KEY, |v| {
        v["open"] == true
    })
    .await;
    wait_slice(
        &fixture,
        "lyrics synced loaded",
        "lyrics:soundcloud:tracks:701",
        |v| v["status"] == "synced",
    )
    .await;

    let similar = wait_slice(&fixture, "similar loaded", UI_TRACK_SIMILAR_KEY, |v| {
        v["clusters"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;
    assert_eq!(similar["can_play_wave"], true);

    let seed = "soundcloud:tracks:701";
    ui_track_support::start_wave_from_menu(&fixture, &cookie, seed).await;
    wait_slice(&fixture, "seeded wave", sc_player::QUEUE_KEY, |q| {
        q["context"]["kind"] == "similar" && q["context"]["id"] == seed
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.track_play_similar_item",
            json!({ "cluster": "fansAlso", "urn": "soundcloud:tracks:722" }),
        )
        .await;
    let queue = fixture
        .host
        .app()
        .store()
        .get(sc_player::QUEUE_KEY)
        .unwrap();
    assert_eq!(
        queue.value["tracks"],
        json!(["soundcloud:tracks:722", "soundcloud:tracks:723"])
    );

    fixture
        .rpc(
            &cookie,
            "ui.track_play_similar_item",
            json!({ "cluster": "featuredWith", "urn": "soundcloud:tracks:724" }),
        )
        .await;
    let queue = fixture
        .host
        .app()
        .store()
        .get(sc_player::QUEUE_KEY)
        .unwrap();
    assert_eq!(
        queue.value["tracks"],
        json!(["soundcloud:tracks:724", "soundcloud:tracks:725"])
    );

    let sleeve = wait_slice(&fixture, "sleeve loaded", UI_TRACK_SLEEVE_KEY, |v| {
        v["related"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    assert_eq!(sleeve["favoriters"].as_array().unwrap().len(), 2);

    fixture
        .rpc(
            &cookie,
            "ui.track_edit",
            json!({
                "title": "Renamed Signal",
                "description": "Updated",
                "genre": "Ambient",
                "tags": ["calm"]
            }),
        )
        .await;
    let edited = wait_slice(&fixture, "stale edit preserved", UI_TRACK_HERO_KEY, |v| {
        v["title"] == "Renamed Signal"
    })
    .await;
    assert_eq!(edited["genre"], "Ambient");

    fixture
        .rpc(
            &cookie,
            "ui.track_mount",
            json!({ "urn": "soundcloud:tracks:702" }),
        )
        .await;
    let snip = wait_slice(
        &fixture,
        "snip-policy track loaded",
        UI_TRACK_HERO_KEY,
        |v| v["urn"] == "soundcloud:tracks:702" && v["loaded"] == true,
    )
    .await;
    assert!(snip.get("locked").is_none());
    assert_eq!(snip["playable"], true);
    let played = fixture.rpc(&cookie, "ui.track_play", json!(null)).await;
    assert_eq!(played, json!(true));
}
