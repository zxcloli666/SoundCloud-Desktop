use crate::common;

use std::sync::{Arc, Mutex};

use common::eventually;
use reqwest::Client;
use sc_api::testing::{Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup, UI_SHELL_KEY};
use serde_json::{Value, json};

struct RecordingWindow {
    fullscreen_calls: Arc<Mutex<Vec<bool>>>,
}

impl Window for RecordingWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, fullscreen: bool) -> Result<(), PortError> {
        self.fullscreen_calls.lock().unwrap().push(fullscreen);
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(self
            .fullscreen_calls
            .lock()
            .unwrap()
            .last()
            .copied()
            .unwrap_or(false))
    }
}

struct Rpc {
    client: Client,
    base: String,
    cookie: String,
}

impl Rpc {
    async fn call(&self, method: &str, args: Value) -> Value {
        let response = self
            .client
            .post(format!("{}/rpc/{method}", self.base))
            .header("cookie", &self.cookie)
            .json(&args)
            .send()
            .await
            .unwrap();
        assert!(response.status().is_success(), "{method}");
        response.json().await.unwrap()
    }
}

fn track(id: u64, title: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 180_000,
        "user": { "id": 10 + id, "urn": format!("soundcloud:users:{}", 10 + id), "username": "Artist" }
    })
}

async fn wait_slice(
    host: &Host,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) {
    eventually(label, || {
        let store = host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn in_app_shortcut_actions_drive_playback_panels_lyrics_scale_fullscreen_and_panic() {
    let dir = tempfile::tempdir().unwrap();
    common::legacy_files(dir.path());
    let api = Server::start(common::answer).await;
    let status = Server::closed().await;
    let mut setup = Setup::in_dir(dir.path());
    setup.api = endpoints(&api.base, &api.base, &status);
    setup.bases = common::bases(&api.base);
    setup.images_upstream = status.clone();
    setup.news.raw_base = status.clone();
    setup.pay.base = status.clone();
    setup.silent = true;
    setup.scrobble = sc_scrobble::Endpoints {
        lastfm_api: status.clone(),
        lastfm_auth_page: status.clone(),
        listenbrainz_api: status.clone(),
        listenbrainz_site: status,
    };

    let fullscreen_calls = Arc::new(Mutex::new(Vec::new()));
    let window = Arc::new(RecordingWindow {
        fullscreen_calls: Arc::clone(&fullscreen_calls),
    });
    let host = Host::start(setup, window, None).await.unwrap();
    let url = host.issue_url();
    let (base, token) = url.split_once("/#t=").unwrap();
    let client = Client::new();
    let login = client
        .post(format!("{base}/auth"))
        .json(&json!({ "token": token }))
        .send()
        .await
        .unwrap();
    let cookie = login.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let rpc = Rpc {
        client,
        base: base.to_owned(),
        cookie,
    };

    let tracks = vec![track(301, "First Song"), track(302, "Second Song")];
    rpc.call(
        "player.play",
        json!({ "track": tracks[0], "queue": tracks }),
    )
    .await;
    wait_slice(&host, "playing", sc_player::NOW_KEY, |v| {
        v["track"] == "soundcloud:tracks:301" && v["playing"] == true
    })
    .await;
    let engine = host.app().state::<sc_audio::Engine>().clone();
    eventually("track loaded", || {
        let engine = engine.clone();
        async move { engine.has_track() }
    })
    .await;

    rpc.call("player.toggle", json!(null)).await;
    wait_slice(&host, "paused", sc_player::NOW_KEY, |v| {
        v["playing"] == false
    })
    .await;

    rpc.call("player.seek", json!({ "pos": 5.0 })).await;
    wait_slice(&host, "seeked", sc_player::CLOCK_KEY, |v| {
        v["pos"].as_f64().is_some_and(|p| p >= 4.5)
    })
    .await;

    rpc.call("player.set_volume", json!({ "volume": 85 })).await;
    wait_slice(&host, "volume", sc_player::NOW_KEY, |v| v["volume"] == 85).await;

    rpc.call("player.toggle_mute", json!(null)).await;
    wait_slice(&host, "muted", sc_player::NOW_KEY, |v| {
        v["volume"] == 0 && v["muted_volume"] == 85
    })
    .await;

    rpc.call("player.toggle_shuffle", json!(null)).await;
    rpc.call("player.toggle_repeat", json!(null)).await;
    wait_slice(&host, "shuffle+repeat", sc_player::QUEUE_KEY, |v| {
        v["shuffle"] == true && v["repeat"] != "none"
    })
    .await;

    rpc.call("player.ab_cycle", json!({ "pos": 2.0 })).await;
    rpc.call("player.ab_cycle", json!({ "pos": 8.0 })).await;
    wait_slice(&host, "ab loop", sc_player::NOW_KEY, |v| {
        v["ab_loop"]["a"] == 2.0 && v["ab_loop"]["b"] == 8.0
    })
    .await;

    rpc.call("player.next", json!(null)).await;
    wait_slice(&host, "next", sc_player::NOW_KEY, |v| {
        v["track"] == "soundcloud:tracks:302"
    })
    .await;

    rpc.call("player.prev", json!(null)).await;
    wait_slice(&host, "prev", sc_player::NOW_KEY, |v| {
        v["track"] == "soundcloud:tracks:301"
    })
    .await;

    let urn = "soundcloud:tracks:301";
    rpc.call("lyrics.step_offset", json!({ "urn": urn, "direction": 1 }))
        .await;
    let lyrics = host.app().state::<sc_lyrics::Lyrics>();
    assert!((lyrics.offset(urn) - 0.5).abs() < 1e-6);
    rpc.call("lyrics.step_offset", json!({ "urn": urn, "direction": -1 }))
        .await;
    assert!(lyrics.offset(urn).abs() < 1e-6);

    let store = host.app().store();
    rpc.call("settings.desktop_toggle_sidebar", json!(null))
        .await;
    assert_eq!(
        store.get(scd_settings::SLICE_KEY).unwrap().value["sidebar_collapsed"],
        true
    );

    for (action, expected) in [("in", 120), ("out", 110), ("reset", 100)] {
        rpc.call("settings.desktop_step_scale", json!({ "action": action }))
            .await;
        assert_eq!(
            store.get(scd_settings::SLICE_KEY).unwrap().value["ui_scale"],
            expected
        );
    }

    rpc.call("window.set_fullscreen", json!({ "fullscreen": true }))
        .await;
    rpc.call("window.set_fullscreen", json!({ "fullscreen": false }))
        .await;
    assert_eq!(*fullscreen_calls.lock().unwrap(), vec![true, false]);

    rpc.call("ui.toggle_queue", json!(null)).await;
    rpc.call("ui.toggle_lyrics", json!(null)).await;
    rpc.call("ui.toggle_shortcuts", json!(null)).await;
    let shell = store.get(UI_SHELL_KEY).unwrap().value;
    assert_eq!(shell["queue_open"], true);
    assert_eq!(shell["lyrics_open"], true);
    assert_eq!(shell["shortcuts_open"], true);

    rpc.call("ui.close_overlay", json!(null)).await;
    assert_eq!(
        store.get(UI_SHELL_KEY).unwrap().value["shortcuts_open"],
        false
    );

    rpc.call(
        "settings.desktop_patch",
        json!({ "custom_css": "[data-ui=\"app\"]{opacity:0.95}", "custom_css_enabled": true }),
    )
    .await;
    let panic_on = rpc.call("themes.panic_toggle", json!(null)).await;
    assert_eq!(panic_on["safe_mode"], true);
    assert!(host.themes().custom_css().suppressed);
}
