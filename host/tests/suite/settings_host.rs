use crate::common;

use serde_json::json;

use common::{next, next_slice, slice, subscribe};

#[tokio::test]
async fn the_system_locale_picks_the_language_of_a_fresh_data_dir() {
    let russian = common::start_custom(|_| {}, |setup| setup.locale = Some("ru-RU".into())).await;
    let cookie = russian.login().await;
    let mut socket = russian.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[sc_settings::SLICE_KEY]).await;
    assert_eq!(slice(&snapshot, sc_settings::SLICE_KEY)["language"], "ru");

    let unknown = common::start_custom(|_| {}, |setup| setup.locale = Some("xx-XX".into())).await;
    let cookie = unknown.login().await;
    let mut socket = unknown.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[sc_settings::SLICE_KEY]).await;
    assert_eq!(slice(&snapshot, sc_settings::SLICE_KEY)["language"], "en");

    let none = common::start().await;
    let cookie = none.login().await;
    let mut socket = none.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[sc_settings::SLICE_KEY]).await;
    assert_eq!(slice(&snapshot, sc_settings::SLICE_KEY)["language"], "en");
}

#[tokio::test]
async fn the_offline_bypass_rpc_reaches_the_hosts_slice() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[sc_api::HOSTS_KEY]).await;
    assert_eq!(slice(&snapshot, sc_api::HOSTS_KEY)["offline_bypass"], false);
    fixture
        .rpc(
            &cookie,
            "api.set_offline_bypass",
            json!({ "enabled": true }),
        )
        .await;
    loop {
        let hosts = next_slice(&mut socket, sc_api::HOSTS_KEY).await;
        if hosts["offline_bypass"] == true {
            break;
        }
    }
    fixture
        .rpc(
            &cookie,
            "api.set_offline_bypass",
            json!({ "enabled": false }),
        )
        .await;
    loop {
        let hosts = next_slice(&mut socket, sc_api::HOSTS_KEY).await;
        if hosts["offline_bypass"] == false {
            break;
        }
    }
}

#[tokio::test]
async fn a_library_notice_reaches_the_bus() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &[sc_library::NOTICE_EVENT]).await;
    let deleted = fixture
        .rpc(
            &cookie,
            "library.comment_delete",
            json!({ "track": "soundcloud:tracks:1", "comment": "soundcloud:comments:9" }),
        )
        .await;
    assert_eq!(deleted, true);
    let notice = loop {
        let message = next(&mut socket).await;
        if message["type"] == "event" && message["name"] == sc_library::NOTICE_EVENT {
            break message["payload"].clone();
        }
    };
    assert_eq!(notice["kind"], "comment_deleted", "{notice}");
    assert_eq!(notice["comment"], "soundcloud:comments:9");
    let undone = fixture
        .rpc(
            &cookie,
            "library.comment_undo_delete",
            json!({ "comment": "soundcloud:comments:9" }),
        )
        .await;
    assert_eq!(undone, true);
}
