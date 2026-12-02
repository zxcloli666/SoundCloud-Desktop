mod common;
#[path = "rooms_support/mod.rs"]
mod support;

use std::time::Duration;

use common::{FAKE_TOKEN, eventually, slice, subscribe};
use sc_auth::Auth;
use sc_rooms::{CHAT_KEY, OPEN_KEY, STATE_KEY, SYNC_KEY};
use scd_discord::{DiscordConfig, Party};
use serde_json::json;
use support::{
    CREATED_AT, HOST_CODE, INVITE_CODE, Parties, Recording, point_api, rooms_server, store_slice,
    track,
};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn rooms_slices_rpc_invite_link_discord_party_and_sign_out_through_the_host() {
    let (server, api_state, _gate) = rooms_server().await;
    let parties = Parties::default();
    let driver = Recording(parties.clone());
    let base = server.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            point_api(setup, base);
            setup.discord = DiscordConfig::custom(Box::new(driver));
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[STATE_KEY, SYNC_KEY, OPEN_KEY, CHAT_KEY]).await;
    assert_eq!(slice(&snapshot, STATE_KEY)["phase"], "idle");
    assert_eq!(slice(&snapshot, SYNC_KEY)["phase"], "idle");
    assert_eq!(slice(&snapshot, OPEN_KEY)["loaded"], false);
    assert_eq!(slice(&snapshot, CHAT_KEY)["link"], "idle");

    let app = fixture.host.app();
    app.state::<Auth>().set_session(FAKE_TOKEN).await.unwrap();
    eventually("the signed-in profile loads", || async {
        app.state::<Auth>().session().user.is_some()
    })
    .await;

    let open = app.dispatch("rooms.open_list", json!(null)).await.unwrap();
    assert_eq!(open["loaded"], true);
    assert_eq!(open["rooms"][0]["hostId"], "99");

    let created = app
        .dispatch(
            "rooms.create",
            json!({ "public": false, "title": "  Night   Mix  " }),
        )
        .await
        .unwrap();
    assert_eq!(created["phase"], "live");
    assert_eq!(created["role"], "host");
    assert_eq!(created["code"], HOST_CODE);

    let share = app.dispatch("rooms.share_text", json!(null)).await.unwrap();
    assert!(share.as_str().unwrap().contains(HOST_CODE));

    let toggled = app
        .dispatch("rooms.set_public", json!({ "public": true }))
        .await
        .unwrap();
    assert_eq!(toggled["public"], true);
    assert!(app.dispatch("rooms.sync_stats", json!(null)).await.unwrap()["nudging"].is_boolean());

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    eventually("discord party set from room", || async {
        parties.last()
            == Some(Some(Party {
                id: format!("together-7-{CREATED_AT}"),
                size: 1,
                max: 10,
            }))
    })
    .await;

    app.dispatch("rooms.leave", json!(null)).await.unwrap();
    assert_eq!(store_slice(&fixture.host, STATE_KEY)["phase"], "idle");
    assert!(
        api_state
            .lock()
            .unwrap()
            .left
            .contains(&HOST_CODE.to_owned())
    );
    eventually("discord party cleared after leave", || async {
        parties.last() == Some(None)
    })
    .await;

    app.dispatch(
        "link.incoming",
        json!({ "text": "scd://invite?token=abcdefghijklmnopqrstuv" }),
    )
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert_eq!(store_slice(&fixture.host, STATE_KEY)["phase"], "idle");

    app.dispatch(
        "link.incoming",
        json!({ "text": format!("scd://invite?token={INVITE_CODE}") }),
    )
    .await
    .unwrap();
    eventually("invite link joined room", || async {
        let state = store_slice(&fixture.host, STATE_KEY);
        state["phase"] == "live" && state["code"] == INVITE_CODE && state["role"] == "guest"
    })
    .await;

    app.dispatch("auth.logout", json!(null)).await.unwrap();
    eventually("sign-out clears rooms slices", || async {
        let state = store_slice(&fixture.host, STATE_KEY);
        let sync = store_slice(&fixture.host, SYNC_KEY);
        let open = store_slice(&fixture.host, OPEN_KEY);
        let chat = store_slice(&fixture.host, CHAT_KEY);
        state["phase"] == "idle"
            && state["code"].is_null()
            && sync["phase"] == "idle"
            && sync["onlineCount"] == 0
            && open["loaded"] == false
            && open["rooms"].as_array().unwrap().is_empty()
            && chat["link"] == "idle"
    })
    .await;
}
