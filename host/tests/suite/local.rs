use crate::common;

use std::fs;

use common::media_files::{flac_bytes, minimal_png, wav_bytes};
use common::{Fixture, next_slice, slice, subscribe};
use reqwest::StatusCode;
use sc_app::Scope;
use scd_dialogs::DialogsConfig;
use scd_opener::OpenAction;
use serde_json::{Value, json};
use tempfile::TempDir;

fn music() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("morning.wav"), wav_bytes(1.5)).unwrap();
    let flac = flac_bytes(
        44_100,
        44_100,
        &[("TITLE", "Covered")],
        Some(&minimal_png()),
    );
    fs::write(dir.path().join("covered.flac"), flac).unwrap();
    dir
}

async fn host_with_folder(music: &TempDir) -> Fixture {
    let answer = vec![music.path().to_path_buf()];
    common::start_custom(
        |_| {},
        move |setup| setup.dialogs = DialogsConfig::with_runner(common::picking(answer)),
    )
    .await
}

async fn imported_urns(fixture: &Fixture, cookie: &str) -> Vec<String> {
    let result = fixture.rpc(cookie, "local.pick_folders", json!(null)).await;
    assert_eq!(result["outcome"], "added");
    let mut socket = fixture.socket(cookie).await;
    let snapshot = subscribe(&mut socket, &["local.library"]).await;
    let library = slice(&snapshot, "local.library");
    assert_eq!(library["count"], 2);
    library["rail_urns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|urn| urn.as_str().unwrap().to_owned())
        .collect()
}

async fn title_of(fixture: &Fixture, cookie: &str, urn: &str) -> String {
    let mut socket = fixture.socket(cookie).await;
    let key = format!("local_track:{urn}");
    let snapshot = subscribe(&mut socket, &[&key]).await;
    slice(&snapshot, &key)["track"]["title"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_picked_folder_becomes_a_library_the_player_plays_and_reveal_reaches_the_opener() {
    let music = music();
    let fixture = host_with_folder(&music).await;
    let cookie = fixture.login().await;
    let urns = imported_urns(&fixture, &cookie).await;
    assert_eq!(urns.len(), 2);
    assert!(urns.iter().all(|urn| sc_local::is_local_urn(urn)));
    let mut wav = None;
    for urn in &urns {
        if title_of(&fixture, &cookie, urn).await == "morning" {
            wav = Some(urn.clone());
        }
    }
    let wav = wav.expect("the wav track is in the library");

    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &["player.deck", "player.now"]).await;
    fixture
        .rpc(
            &cookie,
            "local.play",
            json!({ "id": wav, "scope": "library" }),
        )
        .await;
    loop {
        let deck = next_slice(&mut socket, "player.deck").await;
        if deck["file"] == wav && deck["loading"] == false {
            break;
        }
    }
    let mut other = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut other, &["player.now"]).await;
    assert_eq!(slice(&snapshot, "player.now")["track"], wav.as_str());

    let id = sc_local::local_id_of(&wav).unwrap();
    fixture
        .rpc(&cookie, "local.reveal", json!({ "id": id }))
        .await;
    let opened = fixture.opened.lock().unwrap().clone();
    let revealed = opened.iter().find_map(|action| match action {
        OpenAction::Reveal(path) => Some(path.clone()),
        _ => None,
    });
    let expected = fs::canonicalize(music.path().join("morning.wav")).unwrap();
    assert_eq!(revealed, Some(expected));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_cover_route_serves_extracted_art_to_the_main_scope_only() {
    let music = music();
    let fixture = host_with_folder(&music).await;
    let cookie = fixture.login().await;
    let urns = imported_urns(&fixture, &cookie).await;
    let mut covered = None;
    let mut plain = None;
    for urn in &urns {
        let id = sc_local::local_id_of(urn).unwrap().to_owned();
        if title_of(&fixture, &cookie, urn).await == "Covered" {
            covered = Some(id);
        } else {
            plain = Some(id);
        }
    }
    let url = |id: &str| format!("{}/m/{}/{id}/cover", fixture.base, sc_local::COVER_ROUTE);

    let art = fixture
        .client
        .get(url(&covered.unwrap()))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(art.status(), StatusCode::OK);
    assert_eq!(art.headers()["content-type"], "image/png");
    assert_eq!(art.bytes().await.unwrap().as_ref(), minimal_png());

    let none = fixture
        .client
        .get(url(&plain.unwrap()))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(none.status(), StatusCode::NOT_FOUND);
    let bad = fixture
        .client
        .get(url("not-hex"))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
    let anonymous = fixture.client.get(url("abc")).send().await.unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);

    let app = fixture.host.app();
    assert!(app.allows(Scope::Main, sc_local::COVER_ROUTE));
    assert!(!app.allows(Scope::Shared, sc_local::COVER_ROUTE));
}

async fn until_import(socket: &mut common::Socket, done: impl Fn(&Value) -> bool) -> Value {
    loop {
        let import = next_slice(socket, "local.import").await;
        if done(&import) {
            return import;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn native_drop_events_reach_the_import_without_paths_in_the_slices() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &["local.import", "local.library"]).await;
    let drops = tempfile::tempdir().unwrap();
    let song = drops.path().join("dropped.wav");
    fs::write(&song, wav_bytes(1.0)).unwrap();
    let cover = drops.path().join("cover.png");
    fs::write(&cover, minimal_png()).unwrap();
    let paths = vec![song.clone(), cover.clone()];

    fixture.host.drag_enter(&paths);
    until_import(&mut socket, |import| import["dragging"] == 1).await;
    fixture.host.drag_leave();
    until_import(&mut socket, |import| import["dragging"].is_null()).await;

    fixture.host.drag_enter(&paths);
    until_import(&mut socket, |import| import["dragging"] == 1).await;
    fixture.host.drop_paths(paths);
    let import = until_import(&mut socket, |import| !import["last"].is_null()).await;
    assert_eq!(import["dragging"], Value::Null);
    assert_eq!(import["last"]["outcome"], "added");
    assert_eq!(import["last"]["added_ids"].as_array().unwrap().len(), 1);
    let text = import.to_string();
    assert!(!text.contains(drops.path().to_str().unwrap()));
    let library = fixture
        .rpc(&cookie, "local.check_missing", json!(null))
        .await;
    assert_eq!(library, json!([]));
}
