use crate::common;

use common::app_rig::AppRig;
use sc_rpc::RpcError;
use scd_voice_agent::Port;
use scd_voice_agent::tools::open_rooms::{OpenRoomEntry, OpenRoomTrack, pick_open, show_rooms};
use serde_json::{Value, json};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dislike_superlike_and_go_plus_quality_match_old_rules() {
    let rig = AppRig::start(None);

    let dis = rig.run("dislike", json!({ "on": true }));
    assert_eq!(dis.result, json!({ "ok": true }));
    assert!(!dis.returns);
    assert_eq!(
        rig.calls()[0],
        (
            "library.dislike".into(),
            json!({ "urn": "soundcloud:tracks:1" })
        )
    );

    rig.slices.reactions.set(
        "soundcloud:tracks:1",
        json!({ "liked": false, "superliked": false, "disliked": true, "followed": false }),
    );
    rig.clear_calls();
    assert_eq!(
        rig.run("dislike", json!({ "on": true })).result,
        json!({ "ok": true })
    );
    assert!(rig.calls().is_empty());

    assert_eq!(
        rig.run("dislike", json!({ "on": false })).result,
        json!({ "ok": true })
    );
    assert_eq!(
        rig.calls()[0],
        (
            "library.set_disliked".into(),
            json!({ "urn": "soundcloud:tracks:1", "on": false })
        )
    );

    rig.clear_calls();
    let sup = rig.run("superlike", json!({ "on": true }));
    assert_eq!(sup.result, json!({ "ok": true }));
    assert_eq!(
        rig.calls()[0],
        (
            "library.superlike".into(),
            json!({ "urn": "soundcloud:tracks:1", "on": true })
        )
    );

    rig.slices
        .counts
        .set(json!({ "disliked": 0, "superlikes": { "used": 5, "limit": 5 } }));
    rig.on("library.superlike", |_, _, _| Ok(json!(false)));
    let full = rig.run("superlike", json!({ "on": true }));
    assert_eq!(full.result, json!({ "ok": false, "reason": "quota_full" }));
    assert!(full.returns);

    rig.on("link.mobile_set_uq", |_, args, sl| {
        sl.mobile
            .update(|m| m["uq_opt_in"] = json!(args["opt_in"].as_bool().unwrap()));
        Ok(Value::Null)
    });
    rig.clear_calls();
    let read = rig.run("go_plus_quality", json!({}));
    assert_eq!(read.result, json!({ "ok": true, "on": true }));
    assert!(read.returns);
    assert_eq!(
        rig.calls(),
        vec![("link.mobile_refresh".into(), Value::Null)]
    );

    rig.clear_calls();
    let off = rig.run("go_plus_quality", json!({ "on": false }));
    assert_eq!(off.result, json!({ "ok": true, "on": false }));
    assert_eq!(
        rig.calls(),
        vec![
            ("link.mobile_refresh".into(), Value::Null),
            ("link.mobile_set_uq".into(), json!({ "opt_in": false })),
        ]
    );

    rig.slices
        .mobile
        .set(json!({ "loaded": true, "uq_opt_in": false, "uq": "no_go_plus" }));
    let missing = rig.run("go_plus_quality", json!({ "on": true }));
    assert_eq!(
        missing.result,
        json!({ "ok": false, "reason": "no_go_plus" })
    );
    assert!(missing.returns);
    assert_eq!(
        rig.run("go_plus_quality", json!({ "on": "maybe" })).result["reason"],
        "bad_args:on"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn together_and_open_rooms_cover_all_acts_and_context_extras() {
    let rig = AppRig::start(None);
    rig.on("rooms.create", |_, args, sl| {
        let open = args["public"].as_bool().unwrap_or(false);
        let state = json!({
            "phase": "live",
            "role": "host",
            "code": "K7M2QP",
            "public": open,
            "members": [
                { "userId": "u1", "role": "host", "online": true },
                { "userId": "u2", "role": "member", "online": true }
            ]
        });
        sl.rooms_state.set(state.clone());
        Ok(state)
    });
    rig.on("rooms.leave", |_, _, sl| {
        sl.rooms_state.set(json!({
            "phase": "idle",
            "role": null,
            "code": null,
            "public": false,
            "members": []
        }));
        Ok(Value::Null)
    });
    rig.on("rooms.set_public", |_, args, sl| {
        let open = args["public"].as_bool().unwrap();
        sl.rooms_state.update(|s| s["public"] = json!(open));
        Ok(sl.rooms_state.get())
    });
    rig.on("rooms.open_list", |_, _, _| {
        Ok(json!({
            "failed": false,
            "rooms": [
                {
                    "hostId": "h-mira",
                    "hostName": "Mira",
                    "track": { "title": "Faded", "artist": "Psychosis" },
                    "listeners": 3,
                    "capacity": 8,
                    "full": false
                },
                {
                    "hostId": "h-oleg",
                    "hostName": "Big Oleg",
                    "track": { "title": "Night", "artist": "Artist" },
                    "listeners": 8,
                    "capacity": 8,
                    "full": true
                }
            ]
        }))
    });
    rig.on("rooms.join_open", |_, _, sl| {
        let state = json!({ "phase": "live", "role": "guest", "code": "OPEN42", "public": true, "members": [] });
        sl.rooms_state.set(state.clone());
        Ok(state)
    });
    rig.on("rooms.join", |_, args, _| {
        let code = args["code"].as_str().unwrap();
        if code == "FULL23" {
            return Err(RpcError::new("full", "room is full"));
        }
        Err(RpcError::new("not_found", "missing"))
    });

    assert_eq!(
        rig.run("together", json!({ "act": "invite" })).result,
        json!({ "ok": false, "reason": "no_room" })
    );
    let started = rig.run("together", json!({ "act": "start", "open": true }));
    assert_eq!(
        started.result,
        json!({ "ok": true, "code": "K7M2QP", "invite_copied": true })
    );
    let view = rig.bridge.view();
    let room = view.room.unwrap();
    assert!(room.host);
    assert_eq!(room.code, "K7M2QP");
    assert_eq!(room.listeners, 1);
    assert!(room.open);

    assert_eq!(
        rig.run("together", json!({ "act": "join", "code": "ABC234" }))
            .result["reason"],
        "in_room"
    );
    assert_eq!(
        rig.run("together", json!({ "act": "visibility", "open": false }))
            .result,
        json!({ "ok": true, "code": "K7M2QP" })
    );
    assert_eq!(
        rig.run("together", json!({ "act": "invite" })).result,
        json!({ "ok": true, "code": "K7M2QP", "invite_copied": true })
    );
    assert_eq!(
        rig.run("together", json!({ "act": "leave" })).result,
        json!({ "ok": true, "code": null })
    );

    assert_eq!(
        rig.run("together", json!({ "act": "join", "code": "AB" }))
            .result["reason"],
        "bad_code"
    );
    assert_eq!(
        rig.run("together", json!({ "act": "join", "code": "FULL23" }))
            .result["reason"],
        "room_full"
    );
    assert_eq!(
        rig.run("together", json!({ "act": "join", "code": "ABC234" }))
            .result["reason"],
        "bad_code"
    );

    let listed = rig.run("open_rooms", json!({}));
    assert_eq!(listed.result["ok"], true);
    assert_eq!(listed.result["rooms"][0]["host"], "Mira");
    assert_eq!(listed.result["rooms"][0]["track"], "Faded - Psychosis");
    assert_eq!(listed.result["rooms"][1]["host"], "Big Oleg");

    assert_eq!(
        rig.run("together", json!({ "act": "join", "host": "Nobody" }))
            .result["reason"],
        "no_open_room"
    );
    assert_eq!(
        rig.run("together", json!({ "act": "join", "host": "Oleg" }))
            .result["reason"],
        "room_full"
    );
    let joined = rig.run("together", json!({ "act": "join", "host": "Mira" }));
    assert_eq!(joined.result, json!({ "ok": true, "code": "OPEN42" }));
    assert_eq!(
        rig.run("together", json!({ "act": "visibility", "open": false }))
            .result["reason"],
        "not_host"
    );
}

#[test]
fn open_rooms_ranking_and_host_lookup_match_old_rules() {
    let room = |host: &str, listeners: usize, full: bool| OpenRoomEntry {
        host_id: format!("id-{host}"),
        host_name: host.into(),
        track: Some(OpenRoomTrack {
            title: "Faded".into(),
            artist: Some("Psychosis".into()),
        }),
        listeners,
        capacity: 8,
        full,
    };
    let rooms = vec![
        room("Mira", 2, false),
        room("Big Oleg", 7, true),
        room("Kate", 5, false),
    ];
    assert_eq!(pick_open(&rooms, "").unwrap().host_name, "Kate");
    assert!(pick_open(&[room("Big Oleg", 7, true)], "").is_none());
    assert_eq!(pick_open(&rooms, " mira ").unwrap().host_id, "id-Mira");
    assert_eq!(pick_open(&rooms, "oleg").unwrap().host_id, "id-Big Oleg");
    assert!(pick_open(&rooms, "Nobody").is_none());

    let shown = show_rooms(&rooms);
    let summary: Vec<(&str, Option<&str>, bool)> = shown
        .iter()
        .map(|r| (r.host.as_str(), r.track.as_deref(), r.full))
        .collect();
    assert_eq!(
        summary,
        vec![
            ("Kate", Some("Faded - Psychosis"), false),
            ("Mira", Some("Faded - Psychosis"), false),
            ("Big Oleg", Some("Faded - Psychosis"), true),
        ]
    );

    let many: Vec<OpenRoomEntry> = (0..12).map(|i| room(&format!("H{i}"), i, false)).collect();
    assert_eq!(show_rooms(&many).len(), 8);
}
