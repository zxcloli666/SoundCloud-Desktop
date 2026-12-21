use std::time::Duration;

use futures_util::StreamExt;
use sc_audio::Engine;
use sc_player::{CLOCK_KEY, NOW_KEY, Player, SPECTRUM_STREAM};
use scd_discord::DiscordConfig;
use scd_host::{UI_HOME_UP_NEXT_KEY, UI_PLAYER_TRACK_KEY};
use scd_media_keys::MediaKeysConfig;
use serde_json::json;
use tokio::sync::mpsc;
use tokio::time::timeout;

use crate::common::{self, eventually, next, slice, subscribe};
use crate::hidden_playback_support::{
    DiscordLog, MediaLog, assert_silent, plain_track, send, show_main, ui_track_urn, wait_binary,
};

const TRACK_1: &str = "soundcloud:tracks:1";
const TRACK_2: &str = "soundcloud:tracks:2";
const TRACK_3: &str = "soundcloud:tracks:3";
const TRACK_4: &str = "soundcloud:tracks:4";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn hidden_main_gets_no_frames_while_playback_media_keys_discord_and_overlay_run() {
    let media = MediaLog::default();
    let discord = DiscordLog::default();
    let (media_for_host, discord_for_host) = (media.clone(), discord.clone());
    let (_tx, rx) = mpsc::unbounded_channel();

    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.media_keys = MediaKeysConfig::custom(Box::new(media_for_host), Some(rx));
            setup.discord = DiscordConfig::custom(Box::new(discord_for_host));
        },
    )
    .await;
    let cookie = fixture.login().await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "discord_rpc_enabled": true, "discord_rpc_lyrics": true }),
        )
        .await;

    let mut main = fixture.socket(&cookie).await;
    show_main(&fixture, &mut main).await;
    subscribe(
        &mut main,
        &[NOW_KEY, CLOCK_KEY, UI_PLAYER_TRACK_KEY, UI_HOME_UP_NEXT_KEY],
    )
    .await;
    send(
        &mut main,
        json!({ "type": "listen", "streams": [SPECTRUM_STREAM] }),
    )
    .await;
    assert_eq!(next(&mut main).await["type"], "streams");

    let queue = vec![
        plain_track(1, TRACK_1),
        plain_track(2, TRACK_2),
        plain_track(3, TRACK_3),
        plain_track(4, TRACK_4),
    ];
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": queue[0], "queue": queue }),
        )
        .await;

    let engine = fixture.host.app().state::<Engine>().clone();
    let player = fixture.host.app().state::<Player>().clone();
    let _ = wait_binary(&mut main).await;
    assert!(engine.spectrum_running());
    eventually("ui.player_track shows track 1", || async {
        ui_track_urn(&fixture.host) == TRACK_1
    })
    .await;

    fixture.host.set_surface("main", false);
    send(
        &mut main,
        json!({ "type": "visibility", "surface": "main", "visible": false }),
    )
    .await;
    eventually("drawing off and fft stopped", || {
        let (app, engine) = (fixture.host.app().clone(), engine.clone());
        async move { !app.drawing() && !engine.spectrum_running() }
    })
    .await;
    while timeout(Duration::from_millis(80), main.next())
        .await
        .is_ok()
    {}

    fixture.rpc(&cookie, "player.next", json!(null)).await;
    eventually("media keys and discord saw Song 2", || {
        let (media, discord) = (media.clone(), discord.clone());
        async move { media.has("Song 2") && discord.has("Song 2 | la la la") }
    })
    .await;
    assert!(!engine.spectrum_running());
    assert_eq!(ui_track_urn(&fixture.host), TRACK_1);
    assert_silent(&mut main, Duration::from_millis(300)).await;

    let mut overlay = fixture.socket(&cookie).await;
    send(
        &mut overlay,
        json!({ "type": "visibility", "visible": true }),
    )
    .await;
    let overlay_snap = subscribe(&mut overlay, &[NOW_KEY, CLOCK_KEY, UI_PLAYER_TRACK_KEY]).await;
    assert_eq!(slice(&overlay_snap, NOW_KEY)["track"], TRACK_2);
    assert!(fixture.host.app().drawing());

    send(
        &mut overlay,
        json!({ "type": "listen", "streams": [SPECTRUM_STREAM] }),
    )
    .await;
    while next(&mut overlay).await["type"] != "streams" {}
    let _ = wait_binary(&mut overlay).await;
    assert!(engine.spectrum_running());

    fixture.rpc(&cookie, "player.next", json!(null)).await;
    eventually("overlay sees track 3", || async {
        player.now().track.as_deref() == Some(TRACK_3)
    })
    .await;
    let mut saw_track_3 = false;
    for _ in 0..20 {
        let msg = next(&mut overlay).await;
        if msg["type"] == "slice" && msg["key"] == NOW_KEY && msg["value"]["track"] == TRACK_3 {
            saw_track_3 = true;
            break;
        }
    }
    assert!(saw_track_3, "overlay never received track 3 update");
    eventually("ui.player_track shows track 3 for overlay", || async {
        ui_track_urn(&fixture.host) == TRACK_3
    })
    .await;
    assert_silent(&mut main, Duration::from_millis(250)).await;

    drop(overlay);
    eventually("drawing off after overlay closed", || {
        let (app, engine) = (fixture.host.app().clone(), engine.clone());
        async move { !app.drawing() && !engine.spectrum_running() }
    })
    .await;

    fixture.rpc(&cookie, "player.next", json!(null)).await;
    eventually("media keys and discord saw Song 4 while hidden", || {
        let (media, discord) = (media.clone(), discord.clone());
        async move { media.has("Song 4") && discord.has("Song 4 | la la la") }
    })
    .await;
    assert_eq!(ui_track_urn(&fixture.host), TRACK_3);
    assert_silent(&mut main, Duration::from_millis(250)).await;

    show_main(&fixture, &mut main).await;
    let resync = next(&mut main).await;
    assert_eq!(resync["type"], "snapshot");
    assert_eq!(slice(&resync, NOW_KEY)["track"], TRACK_4);
    let _ = wait_binary(&mut main).await;
    assert!(engine.spectrum_running());
    eventually("ui.player_track caught up to track 4", || async {
        ui_track_urn(&fixture.host) == TRACK_4
    })
    .await;
}
