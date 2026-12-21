use crate::common;

use std::fs;

use common::media_files::wav_bytes;
use common::{Socket, eventually, next_slice, slice, subscribe};
use sc_import::{NOTICE_EVENT, STATE_KEY, SYNC_KEY};
use scd_dialogs::DialogsConfig;
use scd_keychain::KeychainHandle;
use serde_json::{Value, json};

const LIST: &str = "Artist One - First Song\nArtist Two - Second Song\n";
const LEGACY_TOKEN: &str = "legacy-ym-token";
const ACCOUNT_ENTRY: &str = "import-ym-soundcloud-users-7";
const LEGACY_ENTRY: &str = "import-ym-legacy";

fn secret(keychain: &KeychainHandle, name: &str) -> Option<String> {
    let secret = keychain.get_secret(name).unwrap()?;
    Some(String::from_utf8(secret.to_vec()).unwrap())
}

#[tokio::test]
async fn the_old_ym_token_moves_into_the_keychain_under_the_account() {
    let fixture = common::start_with(|dir| {
        common::legacy_files(dir);
        let sync = json!({ "ymToken": LEGACY_TOKEN, "entries": [] });
        fs::write(dir.join("import_sync.json"), sync.to_string()).unwrap();
    })
    .await;
    let keychain = fixture.host.keychain();
    eventually("the token is kept under the account", async || {
        secret(&keychain, ACCOUNT_ENTRY).as_deref() == Some(LEGACY_TOKEN)
    })
    .await;
    assert_eq!(secret(&keychain, LEGACY_ENTRY), None);
    let old_file = fs::read_to_string(fixture.dir.path().join("import_sync.json")).unwrap();
    assert!(!old_file.contains(LEGACY_TOKEN), "{old_file}");

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[SYNC_KEY]).await;
    assert_eq!(slice(&snapshot, SYNC_KEY)["ym_connected"], true);

    fixture.rpc(&cookie, "auth.logout", json!(null)).await;
    loop {
        let sync = next_slice(&mut socket, SYNC_KEY).await;
        if sync["ym_connected"] == false {
            break;
        }
    }
    assert_eq!(
        secret(&keychain, ACCOUNT_ENTRY).as_deref(),
        Some(LEGACY_TOKEN),
        "the account gets its token back on the next sign-in"
    );
}

#[tokio::test]
async fn a_picked_list_file_reaches_the_import_state() {
    let lists = tempfile::tempdir().unwrap();
    let path = lists.path().join("playlist.txt");
    fs::write(&path, LIST).unwrap();
    let answer = vec![path];
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.dialogs = DialogsConfig::with_runner(common::picking(answer))
    })
    .await;
    let cookie = fixture.login().await;
    let picked = fixture
        .rpc(&cookie, "import.pick_list_file", json!(null))
        .await;
    assert_eq!(picked["text"], LIST);
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[STATE_KEY]).await;
    assert_eq!(slice(&snapshot, STATE_KEY)["phase"], "idle");
    fixture
        .rpc(
            &cookie,
            "import.start",
            json!({ "kind": "text", "text": picked["text"] }),
        )
        .await;
    let state = next_slice(&mut socket, STATE_KEY).await;
    assert_ne!(state["phase"], "idle", "{state}");
    assert_eq!(state["kind"], "text", "{state}");
}

async fn next_state(socket: &mut Socket) -> Value {
    next_slice(socket, STATE_KEY).await
}

#[tokio::test]
async fn dragging_a_list_file_shows_the_drop_hint_until_it_leaves() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[STATE_KEY]).await;
    assert_eq!(slice(&snapshot, STATE_KEY)["dropping"], false);
    let list = fixture.dir.path().join("Mix.TSV");
    let image = fixture.dir.path().join("cover.png");

    fixture.host.drag_enter(std::slice::from_ref(&image));
    fixture.host.drag_enter(&[image, list]);
    assert_eq!(next_state(&mut socket).await["dropping"], true);
    fixture.host.drag_leave();
    assert_eq!(next_state(&mut socket).await["dropping"], false);
}

#[tokio::test]
async fn a_dropped_list_file_opens_the_import_dialog_with_its_text() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &[STATE_KEY]).await;
    let list = fixture.dir.path().join("Mix.TSV");
    fs::write(&list, LIST).unwrap();
    let image = fixture.dir.path().join("cover.png");
    fixture.host.drag_enter(&[image.clone(), list.clone()]);
    assert_eq!(next_state(&mut socket).await["dropping"], true);
    fixture.host.drop_paths(vec![image, list]);
    let state = next_state(&mut socket).await;
    assert_eq!(state["dropping"], false, "{state}");
    let state = if state["dialog_open"] == true {
        state
    } else {
        next_state(&mut socket).await
    };
    assert_eq!(state["dialog_open"], true, "{state}");
    assert_eq!(state["prefill"], json!({ "tab": "text", "value": LIST }));
}

#[tokio::test]
async fn a_list_file_that_cannot_be_read_gives_a_notice_and_no_dialog() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &[STATE_KEY, NOTICE_EVENT]).await;
    fixture
        .host
        .drop_paths(vec![fixture.dir.path().join("missing.txt")]);
    let notice = loop {
        let message = common::next(&mut socket).await;
        if message["type"] == "event" && message["name"] == NOTICE_EVENT {
            break message["payload"].clone();
        }
    };
    assert_eq!(notice["kind"], "list_file_error", "{notice}");
    let snapshot = subscribe(&mut socket, &[STATE_KEY]).await;
    assert_eq!(slice(&snapshot, STATE_KEY)["dialog_open"], false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_audio_file_dropped_with_a_list_still_goes_to_the_local_library() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &[STATE_KEY, "local.import"]).await;
    let list = fixture.dir.path().join("mix.txt");
    fs::write(&list, LIST).unwrap();
    let song = fixture.dir.path().join("dropped.wav");
    fs::write(&song, wav_bytes(1.0)).unwrap();
    fixture.host.drop_paths(vec![list, song]);
    let (mut opened, mut added) = (false, false);
    while !(opened && added) {
        let message = common::next(&mut socket).await;
        if message["type"] != "slice" {
            continue;
        }
        match message["key"].as_str() {
            Some(STATE_KEY) => opened |= message["value"]["dialog_open"] == true,
            Some("local.import") => added |= message["value"]["last"]["outcome"] == "added",
            _ => {}
        }
    }
}
