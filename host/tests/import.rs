mod common;

use std::fs;

use common::{eventually, next_slice, slice, subscribe};
use sc_import::{STATE_KEY, SYNC_KEY};
use scd_dialogs::DialogsConfig;
use scd_keychain::KeychainHandle;
use serde_json::json;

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
    assert_eq!(slice(&snapshot, SYNC_KEY)["ymConnected"], true);

    fixture.rpc(&cookie, "auth.logout", json!(null)).await;
    loop {
        let sync = next_slice(&mut socket, SYNC_KEY).await;
        if sync["ymConnected"] == false {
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

#[tokio::test]
async fn a_dropped_list_file_opens_the_import_dialog_with_its_text() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &[STATE_KEY]).await;
    let list = fixture.dir.path().join("Mix.TSV");
    fs::write(&list, LIST).unwrap();
    let image = fixture.dir.path().join("cover.png");
    fixture.host.drop_paths(vec![image, list]);
    let state = next_slice(&mut socket, STATE_KEY).await;
    assert_eq!(state["dialogOpen"], true, "{state}");
    assert_eq!(state["prefill"], json!({ "tab": "text", "value": LIST }));
}
