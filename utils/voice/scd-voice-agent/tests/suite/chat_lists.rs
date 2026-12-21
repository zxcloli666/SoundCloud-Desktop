use crate::common;

use common::app_rig::AppRig;
use scd_voice_agent::{Stack, TurnCache, VoiceIntent};
use serde_json::{Value, json};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn list_tracks_pages_clamps_filters_by_artist_and_loads_more_pages() {
    let rig = AppRig::start(None);
    for n in 1..=35 {
        let artist = if n % 5 == 0 { "Psychosis" } else { "Other" };
        let title = if n == 10 {
            "gothrussia".to_owned()
        } else {
            format!("Track {n}")
        };
        rig.slices.tracks.set(
            &format!("soundcloud:tracks:{n}"),
            json!({
                "urn": format!("soundcloud:tracks:{n}"),
                "title": title,
                "duration": 200_000,
                "user": { "username": artist }
            }),
        );
    }
    let page1: Vec<String> = (1..=20).map(|n| format!("soundcloud:tracks:{n}")).collect();
    let page2: Vec<String> = (1..=35).map(|n| format!("soundcloud:tracks:{n}")).collect();
    let p1 = page1.clone();
    let p2 = page2.clone();
    rig.on("library.open", move |_, args, sl| {
        let list = args["key"]["list"].as_str().unwrap();
        if list == "likes" {
            sl.lists.set(
                "likes",
                json!({ "items": p1, "loading": false, "loading_more": false, "more": true, "updated_at": 1 }),
            );
        } else if list == "history" {
            sl.history.set(
                "h1",
                json!({ "id": "h1", "track_urn": "soundcloud:tracks:5", "title": "Track 5", "artist_name": "Psychosis", "duration": 200_000, "played_at": "2026-12-01" }),
            );
            sl.lists.set(
                "history",
                json!({ "items": ["h1"], "loading": false, "loading_more": false, "more": false, "updated_at": 1 }),
            );
        }
        Ok(json!(format!("list:{list}")))
    });
    rig.on("library.more", move |_, args, sl| {
        if args["key"]["list"] == "likes" {
            sl.lists.set(
                "likes",
                json!({ "items": p2, "loading": false, "loading_more": false, "more": false, "updated_at": 2 }),
            );
        }
        Ok(Value::Null)
    });

    let capped = rig.run(
        "list_tracks",
        json!({ "list": "likes", "from": -3, "count": 500 }),
    );
    assert_eq!(capped.result["ok"], true);
    assert_eq!(capped.result["from"], 1);
    assert_eq!(capped.result["tracks"].as_array().unwrap().len(), 30);
    assert!(rig.calls().iter().any(|(m, _)| m == "library.more"));
    assert!(rig.calls().iter().any(|(m, _)| m == "library.close"));

    let by_artist = rig.run(
        "list_tracks",
        json!({ "list": "likes", "artist": "psychosis" }),
    );
    let rows = by_artist.result["tracks"].as_array().unwrap();
    assert_eq!(rows.len(), 7);
    assert_eq!(rows[0]["n"], 5);
    assert_eq!(rows[1]["n"], 10);
    assert_eq!(rows[1]["title"], "gothrussia");
    assert_eq!(by_artist.result["artist"], "psychosis");

    let hist = rig.run("list_tracks", json!({ "list": "history" }));
    assert_eq!(
        hist.result,
        json!({
            "ok": true,
            "list": "history",
            "from": 1,
            "tracks": [{ "n": 1, "title": "Track 5", "artist": "Psychosis", "id": "soundcloud:tracks:5" }]
        })
    );

    let queued = rig.run("list_tracks", json!({ "list": "queue" }));
    assert_eq!(
        queued.result["tracks"],
        json!([
            { "n": 1, "title": "Track 2", "artist": "Other", "id": "soundcloud:tracks:2" },
            { "n": 2, "title": "Track 3", "artist": "Other", "id": "soundcloud:tracks:3" }
        ])
    );

    let bad = rig.run("list_tracks", json!({ "list": "playlists" }));
    assert_eq!(bad.result["reason"], "bad_args:list");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn play_list_dispatches_exact_rpc_for_each_list_and_pushes_undo() {
    let rig = AppRig::start(None);
    rig.slices.tracks.set(
        "soundcloud:tracks:9",
        json!({ "urn": "soundcloud:tracks:9", "title": "Super 9", "duration": 200_000, "user": { "username": "Psychosis" } }),
    );
    rig.on("library.open", |_, args, sl| {
        let list = args["key"]["list"].as_str().unwrap();
        if list == "superlikes" {
            sl.lists.set(
                "superlikes",
                json!({
                    "items": ["soundcloud:tracks:1", "soundcloud:tracks:9"],
                    "loading": false,
                    "loading_more": false,
                    "more": false,
                    "updated_at": 1
                }),
            );
        } else if list == "history" {
            sl.history.set(
                "row-1",
                json!({ "id": "row-1", "track_urn": "soundcloud:tracks:9", "title": "Super 9", "artist_name": "Psychosis", "duration": 200_000, "played_at": "2026-12-01" }),
            );
            sl.lists.set(
                "history",
                json!({ "items": ["row-1"], "loading": false, "loading_more": false, "more": false, "updated_at": 1 }),
            );
        }
        Ok(json!(format!("list:{list}")))
    });
    rig.on("library.play", |_, args, sl| {
        let start = args["start"].as_str().unwrap_or("soundcloud:tracks:9");
        let urn = if start == "row-1" {
            "soundcloud:tracks:9"
        } else {
            start
        };
        sl.now.set(
            json!({ "track": urn, "playing": true, "volume": 50, "muted_volume": 0, "rate": 1.0 }),
        );
        sl.queue
            .set(json!({ "tracks": [urn], "index": 0, "shuffle": false, "repeat": "off" }));
        Ok(json!(true))
    });
    rig.on("player.play_index", |_, args, sl| {
        let idx = args["index"].as_u64().unwrap() as usize;
        let urn = sl.queue.get()["tracks"][idx].as_str().unwrap().to_owned();
        sl.now.set(
            json!({ "track": urn, "playing": true, "volume": 50, "muted_volume": 0, "rate": 1.0 }),
        );
        sl.queue.update(|q| q["index"] = json!(idx));
        Ok(Value::Null)
    });

    let registry = rig.registry();
    let mut stack = Stack::default();
    let mut cache = TurnCache::default();

    let (ran, undo) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "play_list",
        json!({ "list": "queue", "n": 2 }),
    );
    let ran = ran.unwrap();
    assert_eq!(ran.result, json!({ "ok": true, "started": "Title 3" }));
    assert!(!ran.returns);
    assert_eq!(ran.mark.intent, Some(VoiceIntent::Play));
    assert_eq!(ran.mark.text.as_deref(), Some("Title 3"));
    assert!(undo);
    assert_eq!(
        rig.calls()[0],
        ("player.play_index".into(), json!({ "index": 2 }))
    );

    let past = rig.run("play_list", json!({ "list": "queue", "n": 5 }));
    assert_eq!(past.result, json!({ "ok": false, "reason": "not_found" }));
    assert!(past.returns);

    let zero = rig.run("play_list", json!({ "list": "queue", "n": 0 }));
    assert_eq!(zero.result, json!({ "ok": false, "reason": "not_found" }));

    rig.clear_calls();
    let super_ran = rig.run("play_list", json!({ "list": "superlikes", "n": 2 }));
    assert_eq!(
        super_ran.result,
        json!({ "ok": true, "started": "Super 9" })
    );
    assert!(rig.calls().contains(&(
        "library.play".into(),
        json!({ "key": { "list": "superlikes" }, "start": "soundcloud:tracks:9" })
    )));

    rig.clear_calls();
    let hist_ran = rig.run("play_list", json!({ "list": "history", "n": 1 }));
    assert_eq!(hist_ran.result, json!({ "ok": true, "started": "Super 9" }));
    assert!(rig.calls().contains(&(
        "library.play".into(),
        json!({ "key": { "list": "history" }, "start": "row-1" })
    )));
}
