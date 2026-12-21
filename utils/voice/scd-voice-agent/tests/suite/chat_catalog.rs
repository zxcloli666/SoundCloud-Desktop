use crate::common;

use std::sync::{Arc, Mutex, RwLock};

use common::app_rig::AppRig;
use common::chat::api_for;
use common::http::{Response, Served, serve};
use scd_voice_agent::{ApiCatalog, CatalogLink, Stack, TurnCache, VoiceEntityKind};
use serde_json::{Value, json};
use voice_engine::EntityEvent;
use voice_nlu::Kind;
use voice_resolve::{Entity, Library};

async fn catalog_server(resolve_body: Arc<Mutex<Value>>, tracks_body: Value) -> Served {
    serve(move |req| match req.route() {
        "/search/resolve" => Response::new(200, resolve_body.lock().unwrap().to_string())
            .header("content-type", "application/json"),
        "/search/db/tracks" => {
            Response::new(200, tracks_body.to_string()).header("content-type", "application/json")
        }
        "/search/db/playlists" => {
            Response::new(200, r#"{"collection":[]}"#).header("content-type", "application/json")
        }
        _ => Response::new(404, "{}"),
    })
    .await
}

fn catalog_rig(dir: &std::path::Path, base: &str, owned: Vec<Entity>) -> AppRig {
    let api = api_for(dir, base);
    let lib = Library::new(owned);
    let catalog = ApiCatalog {
        api,
        rt: tokio::runtime::Handle::current(),
        library: Arc::new(RwLock::new(lib)),
    };
    let link = CatalogLink {
        catalog,
        engine: None,
        liked: Arc::new(Vec::new),
    };
    AppRig::start(Some(link))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_play_queue_add_and_play_found_run_through_real_api_and_app() {
    let dir = tempfile::tempdir().unwrap();
    let resolve_body = Arc::new(Mutex::new(json!({
        "results": {
            "artists": [
                { "id": "a1", "kind": "artist", "name": "Скриптонит", "artist": "", "popularity": 0.9 }
            ],
            "tracks": [
                { "id": "soundcloud:tracks:7", "kind": "track", "name": "Положение", "artist": "Скриптонит", "popularity": 0.8 },
                { "id": "soundcloud:tracks:8", "kind": "track", "name": "Положение 2", "artist": "Скриптонит", "popularity": 0.5 },
                { "id": "soundcloud:tracks:9", "kind": "track", "name": "Положение 3", "artist": "Скриптонит", "popularity": 0.4 },
                { "id": "soundcloud:tracks:10", "kind": "track", "name": "Положение 4", "artist": "Скриптонит", "popularity": 0.3 },
                { "id": "soundcloud:tracks:11", "kind": "track", "name": "Положение 5", "artist": "Скриптонит", "popularity": 0.2 }
            ]
        },
        "partial": false
    })));
    let tracks_body = json!({
        "collection": [
            {
                "urn": "soundcloud:tracks:77",
                "title": "Положение Live",
                "user": { "username": "Скриптонит" },
                "playback_count": 5000
            }
        ]
    });
    let server = catalog_server(resolve_body.clone(), tracks_body).await;
    let owned = vec![Entity {
        kind: Kind::Track,
        name: "gothrussia".into(),
        artist: Some("Psychosis".into()),
        popularity: 100,
        id: "soundcloud:tracks:99".into(),
        aliases: vec!["гот раша".into()],
        artist_aliases: vec!["психосис".into()],
    }];
    let rig = catalog_rig(dir.path(), &server.base, owned);
    let registry = rig.registry();
    let mut stack = Stack::default();
    let mut cache = TurnCache::default();

    let (found, _) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "search",
        json!({ "query": "Положение" }),
    );
    let found = found.unwrap();
    assert_eq!(found.result["ok"], true);
    assert!(found.returns);
    let matches = found.result["matches"].as_array().unwrap();
    assert_eq!(matches.len(), 5);
    assert_eq!(matches[0]["kind"], "track");
    assert_eq!(matches[0]["id"], "soundcloud:tracks:7");
    assert!(rig.calls().is_empty());

    let (played, undo) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "play_found",
        json!({ "kind": "track", "id": "soundcloud:tracks:7" }),
    );
    let played = played.unwrap();
    assert_eq!(played.result["ok"], true);
    assert_eq!(played.result["started"]["name"], "Положение");
    assert_eq!(played.mark.kind, Some(VoiceEntityKind::Track));
    assert!(undo);
    assert_eq!(
        rig.calls()[0],
        (
            "library.play".into(),
            json!({ "key": { "list": "track", "urn": "soundcloud:tracks:7" } })
        )
    );

    let (stranger, _) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "play_found",
        json!({ "kind": "track", "id": "soundcloud:tracks:999" }),
    );
    assert_eq!(
        stranger.unwrap().result,
        json!({ "ok": false, "reason": "unknown_id" })
    );

    let (owned_search, _) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "search",
        json!({ "query": "гот раша", "kind": "track" }),
    );
    let owned_hits = owned_search.unwrap().result["matches"]
        .as_array()
        .unwrap()
        .clone();
    assert!(
        owned_hits
            .iter()
            .any(|hit| hit["id"] == "soundcloud:tracks:99")
    );
    assert!(server.count("/search/resolve") >= 2);
    assert!(server.count("/search/db/tracks") >= 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn play_and_queue_add_deduplicate_per_turn_and_retry_after_miss() {
    let dir = tempfile::tempdir().unwrap();
    let resolve_body = Arc::new(Mutex::new(json!({ "results": {}, "partial": false })));
    let server = catalog_server(resolve_body.clone(), json!({ "collection": [] })).await;
    let rig = catalog_rig(dir.path(), &server.base, Vec::new());
    let registry = rig.registry();
    let mut stack = Stack::default();
    let mut cache = TurnCache::default();

    let (missed, _) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "play",
        json!({ "query": "Скриптонит" }),
    );
    assert_eq!(
        missed.unwrap().result,
        json!({ "ok": false, "reason": "not_found" })
    );
    assert!(rig.calls().is_empty());

    *resolve_body.lock().unwrap() = json!({
        "results": {
            "artists": [{ "id": "a1", "kind": "artist", "name": "Скриптонит", "artist": "", "popularity": 0.9 }],
            "tracks": [{ "id": "soundcloud:tracks:7", "kind": "track", "name": "Скриптонит", "artist": "Скриптонит", "popularity": 0.5 }]
        },
        "partial": false
    });

    let (started, undo) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "play",
        json!({ "query": "Скриптонит" }),
    );
    let started = started.unwrap();
    assert_eq!(
        started.result,
        json!({ "ok": true, "started": { "kind": "artist", "name": "Скриптонит", "artist": "" } })
    );
    assert!(undo);
    assert_eq!(
        rig.calls()[0],
        (
            "library.play".into(),
            json!({ "key": { "list": "artist_tracks", "id": "a1", "role": "primary", "sort": "popular" } })
        )
    );

    assert!(
        rig.run_in(
            &registry,
            &mut stack,
            &mut cache,
            "play",
            json!({ "query": " скриптонит " })
        )
        .0
        .is_none()
    );
    assert!(
        rig.run_in(
            &registry,
            &mut stack,
            &mut cache,
            "play",
            json!({ "query": "скриптонит", "kind": "artist" })
        )
        .0
        .is_none()
    );

    let (as_track, _) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "play",
        json!({ "query": "скриптонит", "kind": "track" }),
    );
    assert_eq!(as_track.unwrap().result["started"]["kind"], "track");

    let (queued, _) = rig.run_in(
        &registry,
        &mut stack,
        &mut cache,
        "queue_add",
        json!({ "query": "скриптонит" }),
    );
    assert_eq!(queued.unwrap().result["queued"]["kind"], "artist");
    assert_eq!(rig.calls().last().unwrap().0, "library.queue");

    let empty = rig.run("play", json!({ "query": "   " }));
    assert_eq!(
        empty.result,
        json!({ "ok": false, "reason": "bad_args:query" })
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn play_found_accepts_seeded_context_candidates_only() {
    let rig = AppRig::start(None);
    let candidates = vec![EntityEvent {
        kind: "album",
        name: "Уроборос".into(),
        artist: "Скриптонит".into(),
        popularity: 9,
        id: "alb-1".into(),
    }];
    let queued = rig.run_seeded(
        &candidates,
        "play_found",
        json!({ "kind": "album", "id": "alb-1", "queue": true }),
    );
    assert_eq!(
        queued.result,
        json!({ "ok": true, "queued": { "kind": "album", "name": "Уроборос", "artist": "Скриптонит" } })
    );
    assert_eq!(
        rig.calls()[0],
        (
            "library.queue".into(),
            json!({ "key": { "list": "album", "id": "alb-1" } })
        )
    );
    let wrong_kind = rig.run_seeded(
        &candidates,
        "play_found",
        json!({ "kind": "track", "id": "alb-1" }),
    );
    assert_eq!(
        wrong_kind.result,
        json!({ "ok": false, "reason": "unknown_id" })
    );
}
