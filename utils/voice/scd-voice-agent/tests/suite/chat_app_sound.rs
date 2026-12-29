use crate::common;

use common::app_rig::AppRig;
use serde_json::{Value, json};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_icon_lyrics_queue_list_queue_clear_and_add_to_playlist() {
    let rig = AppRig::start(None);

    let icon = rig.run("app_icon", json!({ "icon": "cat" }));
    assert_eq!(icon.result, json!({ "ok": true, "icon": "cat" }));
    assert_eq!(
        rig.calls()[0],
        ("app_icon.set".into(), json!({ "id": "cat" }))
    );
    let bad_icon = rig.run("app_icon", json!({ "icon": "dog" }));
    assert_eq!(
        bad_icon.result,
        json!({ "ok": false, "reason": "bad_args:icon" })
    );

    rig.clear_calls();
    let open_lyrics = rig.run("lyrics", json!({ "open": true }));
    assert_eq!(open_lyrics.result, json!({ "ok": true }));
    let close_lyrics = rig.run("lyrics", json!({ "open": false }));
    assert_eq!(close_lyrics.result, json!({ "ok": true }));
    assert_eq!(
        rig.calls(),
        vec![
            (
                "lyrics.open".into(),
                json!({ "urn": "soundcloud:tracks:1" })
            ),
            (
                "lyrics.close".into(),
                json!({ "urn": "soundcloud:tracks:1" })
            ),
        ]
    );

    let next = rig.run("queue_list", json!({}));
    assert!(next.returns);
    assert_eq!(
        next.result,
        json!({
            "ok": true,
            "next": [
                { "title": "Title 2", "artist": "Artist 2" },
                { "title": "Title 3", "artist": "Artist 3" }
            ]
        })
    );

    rig.clear_calls();
    assert_eq!(
        rig.run("queue_clear", json!({})).result,
        json!({ "ok": true })
    );
    assert_eq!(
        rig.calls(),
        vec![("player.queue_clear".into(), Value::Null)]
    );

    rig.slices.playlists.set(
        "soundcloud:playlists:10",
        json!({ "urn": "soundcloud:playlists:10", "title": "Ночь в городе" }),
    );
    rig.on("library.open", |_, args, sl| {
        if args["key"]["list"] == "my_playlists" {
            sl.lists.set(
                "my_playlists",
                json!({
                    "items": ["soundcloud:playlists:10"],
                    "loading": false,
                    "loading_more": false,
                    "more": false,
                    "updated_at": 1
                }),
            );
        }
        Ok(json!(format!(
            "list:{}",
            args["key"]["list"].as_str().unwrap()
        )))
    });

    rig.clear_calls();
    let added = rig.run(
        "add_to_playlist",
        json!({ "playlist": " Ночь ", "place": "start" }),
    );
    assert_eq!(
        added.result,
        json!({ "ok": true, "added": "Ночь в городе" })
    );
    assert_eq!(added.mark.text.as_deref(), Some("Ночь в городе"));
    assert!(rig.calls().contains(&(
        "library.playlist_add".into(),
        json!({
            "playlist": "soundcloud:playlists:10",
            "track": "soundcloud:tracks:1",
            "place": "start"
        })
    )));

    let missing = rig.run("add_to_playlist", json!({ "playlist": "nope" }));
    assert_eq!(
        missing.result,
        json!({ "ok": false, "reason": "not_found" })
    );

    rig.clear_calls();
    let picker = rig.run("add_to_playlist", json!({ "place": "end" }));
    assert_eq!(picker.result, json!({ "ok": true }));
    assert_eq!(
        rig.calls(),
        vec![("settings.patch".into(), json!({ "playlist_place": "end" }))]
    );

    rig.slices.now.set(json!({
        "track": "local:tracks:99",
        "playing": true,
        "volume": 50,
        "muted_volume": 0,
        "rate": 1.0
    }));
    assert_eq!(
        rig.run("add_to_playlist", json!({ "playlist": "Ночь" }))
            .result,
        json!({ "ok": false, "reason": "local_track" })
    );

    rig.slices.now.set(
        json!({ "track": null, "playing": false, "volume": 50, "muted_volume": 0, "rate": 1.0 }),
    );
    assert_eq!(
        rig.run("add_to_playlist", json!({})).result,
        json!({ "ok": false, "reason": "nothing_playing" })
    );
    assert_eq!(
        rig.run("lyrics", json!({ "open": true })).result,
        json!({ "ok": false, "reason": "nothing_playing" })
    );
    assert_eq!(
        rig.run("lyrics_align", json!({})).result,
        json!({ "ok": false, "reason": "nothing_playing" })
    );

    rig.slices.now.set(json!({
        "track": "local:tracks:99",
        "playing": true,
        "volume": 50,
        "muted_volume": 0,
        "rate": 1.0
    }));
    assert_eq!(
        rig.run("lyrics_align", json!({})).result,
        json!({ "ok": false, "reason": "local_track" })
    );

    rig.slices.now.set(json!({
        "track": "soundcloud:tracks:1",
        "playing": true,
        "volume": 50,
        "muted_volume": 0,
        "rate": 1.0
    }));
    rig.slices.lyrics.set(
        "soundcloud:tracks:1",
        json!({ "status": "synced", "align_status": "synced", "align_requesting": false }),
    );
    assert_eq!(
        rig.run("lyrics_align", json!({})).result,
        json!({ "ok": false, "reason": "already_synced" })
    );

    rig.slices.lyrics.set(
        "soundcloud:tracks:1",
        json!({ "status": "plain", "align_status": "unavailable", "align_requesting": false }),
    );
    assert_eq!(
        rig.run("lyrics_align", json!({})).result,
        json!({ "ok": false, "reason": "unavailable" })
    );

    rig.slices.lyrics.set(
        "soundcloud:tracks:1",
        json!({ "status": "plain", "align_status": "queued", "align_requesting": false }),
    );
    assert_eq!(
        rig.run("lyrics_align", json!({})).result,
        json!({ "ok": true, "queued": true })
    );

    rig.slices.lyrics.set(
        "soundcloud:tracks:1",
        json!({ "status": "plain", "align_status": "available", "align_requesting": false }),
    );
    rig.clear_calls();
    assert_eq!(
        rig.run("lyrics_align", json!({})).result,
        json!({ "ok": true })
    );
    assert_eq!(
        rig.calls(),
        vec![(
            "lyrics.align".into(),
            json!({ "urn": "soundcloud:tracks:1" })
        )]
    );

    assert_eq!(
        rig.run("lyrics_align", json!({ "mode": "local" })).result,
        json!({ "ok": false, "reason": "model_missing" })
    );

    rig.slices.lyrics.set(
        "soundcloud:tracks:1",
        json!({ "status": "plain", "own": true, "align_status": "available", "align_requesting": false }),
    );
    assert_eq!(
        rig.run("lyrics_align", json!({})).result,
        json!({ "ok": false, "reason": "model_missing" })
    );

    rig.slices.lyrics_align_model.set(json!({
        "id": "test",
        "state": "ready",
        "size_bytes": 100,
        "done_bytes": 100,
        "percent": 100,
        "error": null,
        "pending_urn": null
    }));
    rig.clear_calls();
    assert_eq!(
        rig.run("lyrics_align", json!({ "mode": "local" })).result,
        json!({ "ok": true })
    );
    assert_eq!(
        rig.calls(),
        vec![(
            "lyrics_align.start".into(),
            json!({ "urn": "soundcloud:tracks:1" })
        )]
    );

    rig.slices.lyrics.set(
        "soundcloud:tracks:1",
        json!({ "status": "synced", "has_words": false, "align_status": "synced", "align_requesting": false }),
    );
    assert_eq!(
        rig.run("lyrics_align", json!({ "mode": "server" })).result,
        json!({ "ok": false, "reason": "already_synced" })
    );
    rig.clear_calls();
    assert_eq!(
        rig.run("lyrics_align", json!({ "mode": "local" })).result,
        json!({ "ok": true })
    );
    assert_eq!(
        rig.calls(),
        vec![(
            "lyrics_align.start".into(),
            json!({ "urn": "soundcloud:tracks:1" })
        )]
    );

    rig.slices.lyrics.set(
        "soundcloud:tracks:1",
        json!({ "status": "synced", "has_words": true, "align_status": "synced", "align_requesting": false }),
    );
    assert_eq!(
        rig.run("lyrics_align", json!({ "mode": "local" })).result,
        json!({ "ok": false, "reason": "already_synced" })
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sleep_timer_effect_and_play_station_dispatch_exact_rpcs() {
    let rig = AppRig::start(None);

    let mins = rig.run("sleep_timer", json!({ "when": "minutes", "minutes": 30 }));
    assert_eq!(mins.result, json!({ "ok": true, "minutes": 30 }));
    let end = rig.run("sleep_timer", json!({ "when": "track_end" }));
    assert_eq!(end.result, json!({ "ok": true }));
    let off = rig.run("sleep_timer", json!({ "when": "off" }));
    assert_eq!(off.result, json!({ "ok": true }));
    assert_eq!(
        rig.calls(),
        vec![
            ("sleep.start".into(), json!({ "minutes": 30 })),
            ("sleep.at_track_end".into(), Value::Null),
            ("sleep.cancel".into(), Value::Null),
        ]
    );

    let bad_zero = rig.run("sleep_timer", json!({ "when": "minutes", "minutes": 0 }));
    assert_eq!(
        bad_zero.result,
        json!({ "ok": false, "reason": "bad_minutes", "allowed": "1-600" })
    );
    assert!(bad_zero.returns);
    let bad_high = rig.run("sleep_timer", json!({ "when": "minutes", "minutes": 601 }));
    assert_eq!(bad_high.result["reason"], "bad_minutes");

    rig.slices.now.set(
        json!({ "track": null, "playing": false, "volume": 50, "muted_volume": 0, "rate": 1.0 }),
    );
    assert_eq!(
        rig.run("sleep_timer", json!({ "when": "minutes", "minutes": 15 }))
            .result,
        json!({ "ok": false, "reason": "nothing_playing" })
    );
    assert_eq!(
        rig.run("sleep_timer", json!({ "when": "off" })).result,
        json!({ "ok": true })
    );

    rig.clear_calls();
    for (name, preset) in [
        ("slowed_reverb", "slowed_reverb"),
        ("sped_up", "sped_up"),
        ("eight_d", "eight_d"),
        ("bass", "bass"),
        ("off", "off"),
    ] {
        let ran = rig.run("effect", json!({ "name": name }));
        assert_eq!(ran.result, json!({ "ok": true }), "{name}");
        assert_eq!(
            rig.calls().last().unwrap(),
            &("sound.select_effect".into(), json!({ "preset": preset }))
        );
    }
    assert_eq!(
        rig.run("effect", json!({ "name": "vaporwave" })).result["reason"],
        "bad_args:name"
    );
    let hall = rig.run("effect", json!({ "name": "reverb_hall", "warmth": 70 }));
    assert_eq!(hall.result, json!({ "ok": true }));
    assert_eq!(
        rig.calls().last().unwrap(),
        &(
            "sound.set_fx".into(),
            json!({ "reverb": 0.28, "room": 0.43, "warmth": 0.7 })
        )
    );

    rig.on("library.open", |_, args, sl| {
        if args["key"]["list"] == "home_wave" {
            sl.lists.set(
                "home_wave",
                json!({
                    "items": [],
                    "loading": false,
                    "loading_more": false,
                    "more": false,
                    "updated_at": 1,
                    "page": {
                        "page": "clusters",
                        "clusters": [
                            { "id": "deep_cuts", "tracks": ["soundcloud:tracks:2"], "neighbors": [] },
                            { "id": "discover", "tracks": ["soundcloud:tracks:3"], "neighbors": [] },
                            { "id": "fresh_drops", "tracks": [], "neighbors": [] }
                        ]
                    }
                }),
            );
        }
        Ok(json!("list:home_wave"))
    });
    for (station, start) in [
        ("deep_cuts", "soundcloud:tracks:2"),
        ("discover", "soundcloud:tracks:3"),
    ] {
        rig.clear_calls();
        let played = rig.run("play_station", json!({ "station": station }));
        assert_eq!(played.result, json!({ "ok": true }));
        assert!(!played.returns);
        assert!(
            rig.calls()
                .contains(&("library.home_station".into(), json!({ "station": station })))
        );
        assert!(rig.calls().contains(&(
            "library.play_cluster".into(),
            json!({
                "key": { "list": "home_wave" },
                "cluster": station,
                "start": start
            })
        )));
    }

    let empty = rig.run("play_station", json!({ "station": "fresh_drops" }));
    assert_eq!(empty.result, json!({ "ok": false, "reason": "empty" }));
    assert!(empty.returns);
    assert_eq!(
        rig.run("play_station", json!({ "station": "wave" })).result["reason"],
        "bad_args:station"
    );
}
