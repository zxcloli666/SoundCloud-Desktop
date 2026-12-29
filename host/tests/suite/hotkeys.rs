use crate::common;

use std::sync::{Arc, Mutex};

use common::{eventually, slice, subscribe};
use reqwest::StatusCode;
use sc_library::Library;
use sc_player::Player;
use scd_host::OPEN_PLAYLIST_PICKER_EVENT;
use scd_hotkeys::{
    DEFAULT_MINI_PLAYER_CLICK_THROUGH, HotKey, HotkeyBackend, HotkeysConfig, KeyEvent, KeyState,
    RegisterError, Registrar, SLICE_KEY, parse_accelerator,
};
use serde_json::{Value, json};
use tokio::sync::mpsc;

const TRACK_1: &str = "soundcloud:tracks:1";
const TRACK_2: &str = "soundcloud:tracks:2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Register(u32),
    Unregister(u32),
}

#[derive(Clone, Default)]
struct ScriptedRegistrar {
    ops: Arc<Mutex<Vec<Op>>>,
    registered: Arc<Mutex<Vec<u32>>>,
}

impl ScriptedRegistrar {
    fn take_ops(&self) -> Vec<Op> {
        std::mem::take(&mut self.ops.lock().unwrap())
    }
}

impl Registrar for ScriptedRegistrar {
    fn backend(&self) -> HotkeyBackend {
        HotkeyBackend::Native
    }

    fn register(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let id = hotkey.id();
        self.ops.lock().unwrap().push(Op::Register(id));
        let mut active = self.registered.lock().unwrap();
        if active.contains(&id) {
            return Err(RegisterError::Taken);
        }
        active.push(id);
        Ok(())
    }

    fn unregister(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let id = hotkey.id();
        self.ops.lock().unwrap().push(Op::Unregister(id));
        self.registered
            .lock()
            .unwrap()
            .retain(|&existing| existing != id);
        Ok(())
    }
}

fn track(id: i64, urn: &str, duration: u32) -> Value {
    json!({
        "id": id,
        "urn": urn,
        "title": format!("track {id}"),
        "duration": duration,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

fn press(tx: &mpsc::UnboundedSender<KeyEvent>, accelerator: &str) {
    let id = parse_accelerator(accelerator).unwrap().id();
    tx.send(KeyEvent {
        id,
        state: KeyState::Pressed,
    })
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn hotkeys_drive_player_and_library_and_follow_settings_diffs() {
    let registrar = ScriptedRegistrar::default();
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let reg_for_host = registrar.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.hotkeys = HotkeysConfig::custom(Box::new(reg_for_host), Some(event_rx));
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[SLICE_KEY, OPEN_PLAYLIST_PICKER_EVENT]).await;
    assert_eq!(slice(&snapshot, SLICE_KEY)["backend"], "native");
    assert_eq!(slice(&snapshot, SLICE_KEY)["statuses"], json!({}));

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({
                "global_hotkeys_enabled": true,
                "global_hotkeys": {
                    "mute": "Control+Alt+KeyM",
                    "like": "Control+Alt+KeyL",
                    "dislike": "Control+Alt+KeyD",
                    "add_to_playlist": "Control+Alt+KeyP",
                    "seek_forward": "Control+Alt+Period",
                    "seek_back": "Control+Alt+Comma"
                }
            }),
        )
        .await;

    eventually("all 14 hotkeys registered", || async {
        let status = fixture.host.hotkeys().status();
        status.statuses.len() == 14
    })
    .await;
    assert_eq!(registrar.take_ops().len(), 14);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_set_global_hotkey",
            json!({ "action": "like", "accelerator": "Control+Shift+KeyL" }),
        )
        .await;
    let old_like = parse_accelerator("Control+Alt+KeyL").unwrap().id();
    let new_like = parse_accelerator("Control+Shift+KeyL").unwrap().id();
    eventually("only like hotkey re-registered", || {
        let ops = registrar.ops.lock().unwrap().clone();
        async move { ops == vec![Op::Unregister(old_like), Op::Register(new_like)] }
    })
    .await;
    registrar.take_ops();

    let bad = fixture
        .client
        .post(format!(
            "{}/rpc/settings.desktop_set_global_hotkey",
            fixture.base
        ))
        .header("cookie", &cookie)
        .json(&json!({ "action": "mute", "accelerator": "Control+KeyK" }))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({
                "track": track(1, TRACK_1, 60_000),
                "queue": [track(1, TRACK_1, 60_000), track(2, TRACK_2, 60_000)],
            }),
        )
        .await;
    let player = fixture.host.app().state::<Player>().clone();
    let library = fixture.host.app().state::<Library>().clone();
    assert!(player.now().playing);
    assert_eq!(player.now().track.as_deref(), Some(TRACK_1));

    press(&event_tx, "Control+Alt+Space");
    eventually("playPause pauses player", || {
        let player = player.clone();
        async move { !player.now().playing }
    })
    .await;

    press(&event_tx, "Control+Alt+Space");
    eventually("playPause resumes player", || {
        let player = player.clone();
        async move { player.now().playing }
    })
    .await;

    let start_vol = player.now().volume;
    press(&event_tx, "Control+Alt+ArrowDown");
    eventually("volumeDown lowers volume by 5", || {
        let player = player.clone();
        async move { player.now().volume == start_vol - 5 }
    })
    .await;

    press(&event_tx, "Control+Alt+ArrowUp");
    eventually("volumeUp raises volume by 5", || {
        let player = player.clone();
        async move { player.now().volume == start_vol }
    })
    .await;

    press(&event_tx, "Control+Alt+KeyM");
    eventually("mute sets volume to 0", || {
        let player = player.clone();
        async move { player.now().volume == 0 }
    })
    .await;

    press(&event_tx, "Control+Alt+KeyM");
    eventually("mute restores volume", || {
        let player = player.clone();
        async move { player.now().volume == start_vol }
    })
    .await;

    press(&event_tx, "Control+Alt+Period");
    eventually("seekForward advances position by 10s", || {
        let player = player.clone();
        async move { player.position() >= 9.5 }
    })
    .await;

    press(&event_tx, "Control+Alt+Comma");
    eventually("seekBack rewinds position near 0", || {
        let player = player.clone();
        async move { player.position() < 2.0 }
    })
    .await;

    press(&event_tx, "Control+Alt+ArrowRight");
    eventually("next advances to track 2", || {
        let player = player.clone();
        async move { player.now().track.as_deref() == Some(TRACK_2) }
    })
    .await;

    player.pause();
    player.seek(0.0);
    eventually("track 2 rests paused at its start", || {
        let player = player.clone();
        async move { !player.now().playing && player.position() < 1.0 }
    })
    .await;

    press(&event_tx, "Control+Alt+ArrowLeft");
    eventually("prev returns to track 1", || {
        let player = player.clone();
        async move { player.now().track.as_deref() == Some(TRACK_1) }
    })
    .await;

    assert!(!library.reaction(TRACK_1).liked);
    press(&event_tx, "Control+Shift+KeyL");
    eventually("like marks current track liked", || {
        let library = library.clone();
        async move { library.reaction(TRACK_1).liked }
    })
    .await;

    press(&event_tx, "Control+Shift+KeyL");
    eventually("like toggles current track unliked", || {
        let library = library.clone();
        async move { !library.reaction(TRACK_1).liked }
    })
    .await;

    press(&event_tx, "Control+Alt+KeyP");
    assert_eq!(
        super::tray_menu::next_ws_event(&mut socket, OPEN_PLAYLIST_PICKER_EVENT).await,
        json!({ "urn": TRACK_1 })
    );
    press(&event_tx, "Control+Alt+KeyD");
    eventually("dislike skips the currently playing track", || {
        let player = player.clone();
        async move { player.now().track.as_deref() == Some(TRACK_2) }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn click_through_hotkey_unlocks_while_global_hotkeys_disabled() {
    let registrar = ScriptedRegistrar::default();
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let reg_for_host = registrar.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.hotkeys = HotkeysConfig::custom(Box::new(reg_for_host), Some(event_rx));
        },
    )
    .await;

    let mp = fixture.host.miniplayer().clone();
    let mut cmds = mp.subscribe();
    mp.set_open_state(true);
    mp.set_mode(scd_settings::MiniPlayerMode::Game);
    mp.set_click_through(true).unwrap();
    assert!(mp.status().click_through);
    while cmds.try_recv().is_ok() {}

    press(&event_tx, DEFAULT_MINI_PLAYER_CLICK_THROUGH);
    eventually("click-through unlocks on hotkey press", || {
        let mp = mp.clone();
        async move { !mp.status().click_through }
    })
    .await;
    assert_eq!(cmds.try_recv(), Ok(scd_host::MiniPlayerCommand::Sync));

    mp.set_click_through(true).unwrap();
    assert!(mp.status().click_through);
    fixture
        .host
        .app()
        .dispatch(
            "settings.desktop_set_global_hotkey",
            json!({ "action": "miniPlayerClickThrough", "accelerator": "" }),
        )
        .await
        .unwrap();
    eventually("clearing click-through hotkey exits click-through", || {
        let mp = mp.clone();
        async move { !mp.status().click_through }
    })
    .await;
}
