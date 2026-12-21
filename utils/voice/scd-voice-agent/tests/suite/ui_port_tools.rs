use crate::common;

use std::sync::{Arc, Mutex};

use common::tools::{FakeNotes, run_one};
use sc_player::SavedQueue;
use scd_voice_agent::{
    Playing, Port, Registry, Stack, TRACKS_SHOWN, UiPortError, View, VoiceDomScreen,
    VoiceScreenRow, VoiceSoundView, VoiceUiAnswer, VoiceUiAsk, VoiceUiPanel,
};
use serde_json::{Value, json};

type UiResponder = Box<dyn Fn(&VoiceUiAsk) -> Result<VoiceUiAnswer, UiPortError> + Send + Sync>;

struct UiFakePort {
    view: View,
    slices: Vec<(String, Value)>,
    asks: Arc<Mutex<Vec<VoiceUiAsk>>>,
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    responder: UiResponder,
}

impl Port for UiFakePort {
    fn view(&self) -> View {
        self.view.clone()
    }

    fn saved(&self) -> Option<SavedQueue> {
        None
    }

    fn restore(&self, _: SavedQueue, _: bool) {}

    fn has(&self, _: &str) -> bool {
        true
    }

    fn call(&self, method: &str, args: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), args));
        Ok(Value::Null)
    }

    fn enqueue(&self, _: Value) -> bool {
        true
    }

    fn slice(&self, key: &str) -> Option<Value> {
        self.slices
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }

    fn ui_ask(&self, ask: VoiceUiAsk) -> Result<VoiceUiAnswer, UiPortError> {
        self.asks.lock().unwrap().push(ask.clone());
        (self.responder)(&ask)
    }
}

#[test]
fn screen_open_page_sound_window_and_button_tools_work() {
    let asks = Arc::new(Mutex::new(Vec::new()));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let port = UiFakePort {
        view: View {
            page: "home".into(),
            track: Some(Playing {
                urn: "soundcloud:tracks:9".into(),
                title: "Nightcall".into(),
                artist: "Kavinsky".into(),
                duration: 240.0,
            }),
            ..View::default()
        },
        slices: vec![(
            "track:soundcloud:tracks:9".into(),
            json!({ "scd": { "artist": { "id": "11" }, "album": { "id": "22" } } }),
        )],
        asks: asks.clone(),
        calls: calls.clone(),
        responder: Box::new(|ask| match ask {
            VoiceUiAsk::Screen | VoiceUiAsk::Scroll { .. } => Ok(VoiceUiAnswer::Screen {
                screen: VoiceDomScreen {
                    title: "Home".into(),
                    dialog: None,
                    tracks: (1..=25)
                        .map(|i| VoiceScreenRow {
                            n: i,
                            title: format!("T{i}"),
                            artist: "A".into(),
                            id: format!("id:{i}"),
                            playing: None,
                        })
                        .collect(),
                    controls: Vec::new(),
                    more_below: false,
                },
            }),
            VoiceUiAsk::PlayScreen { n } => Ok(VoiceUiAnswer::PlayScreen {
                started: true,
                title: format!("Track {n}"),
                urn: format!("soundcloud:tracks:{n}"),
            }),
            _ => Ok(VoiceUiAnswer::Ok),
        }),
    };
    let registry = Registry::standard();
    let mut stack = Stack::default();
    let notes = FakeNotes::default();

    let (res, _, _, _) = run_one(&registry, &port, &notes, &mut stack, "screen", json!({}));
    assert_eq!(res.result["ok"], true);
    assert_eq!(res.result["screen"]["page"], "home");
    assert_eq!(
        res.result["screen"]["tracks"].as_array().unwrap().len(),
        TRACKS_SHOWN
    );

    let (res, undo, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "play_screen",
        json!({ "n": 2 }),
    );
    assert_eq!(res.result["ok"], true);
    assert!(undo);
    assert_eq!(res.result["started"], "Track 2");

    let (res, _, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "open_page",
        json!({ "page": "settings", "section": "voice" }),
    );
    assert_eq!(res.result["ok"], true);

    let (res, _, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "open_page",
        json!({ "page": "recap" }),
    );
    assert_eq!(res.result["ok"], true);

    let (res, _, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "open_page",
        json!({ "page": "current_artist" }),
    );
    assert_eq!(res.result["ok"], true);

    let (res, _, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "sound_window",
        json!({ "open": true, "view": "equalizer" }),
    );
    assert_eq!(res.result["ok"], true);

    let (res, _, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "player_button",
        json!({ "button": "mic", "act": "show", "zone": "right" }),
    );
    assert_eq!(res.result["ok"], true);
    assert_eq!(res.result["place"], "home");
    assert_eq!(res.result["hidden"], false);
    assert_eq!(calls.lock().unwrap()[0].0, "settings.desktop_set_layout");

    let (res, _, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "player_button",
        json!({ "button": "mic", "act": "move", "place": "bar", "zone": "title" }),
    );
    assert_eq!(res.result["ok"], false);
    assert_eq!(res.result["reason"], "bad_zone");

    let recorded = asks.lock().unwrap();
    assert!(recorded.iter().any(|a| matches!(a, VoiceUiAsk::Navigate { to, section, .. } if to == "/settings" && section.as_deref() == Some("voice"))));
    assert!(
        recorded
            .iter()
            .any(|a| matches!(a, VoiceUiAsk::Navigate { to, .. } if to == "/recap"))
    );
    assert!(
        recorded
            .iter()
            .any(|a| matches!(a, VoiceUiAsk::Navigate { to, .. } if to == "/artist/11"))
    );
    assert!(recorded.iter().any(|a| matches!(
        a,
        VoiceUiAsk::OpenPanel {
            panel: VoiceUiPanel::Sound,
            open: true,
            view: Some(VoiceSoundView::Equalizer)
        }
    )));
}

#[test]
fn player_button_defaults_to_home_or_bar_from_route_page() {
    let registry = Registry::standard();
    let notes = FakeNotes::default();

    for (page, expected_place, expected_scope) in [
        ("home", "home", "deck"),
        ("library", "bar", "player"),
        ("settings", "bar", "player"),
    ] {
        let asks = Arc::new(Mutex::new(Vec::new()));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let port = UiFakePort {
            view: View {
                page: page.into(),
                ..View::default()
            },
            slices: Vec::new(),
            asks,
            calls: calls.clone(),
            responder: Box::new(|_| {
                Ok(VoiceUiAnswer::Screen {
                    screen: VoiceDomScreen::default(),
                })
            }),
        };
        let mut stack = Stack::default();
        let (res, _, _, _) = run_one(
            &registry,
            &port,
            &notes,
            &mut stack,
            "player_button",
            json!({ "button": "mic", "act": "show", "zone": "right" }),
        );
        assert_eq!(res.result["ok"], true);
        assert_eq!(res.result["place"], expected_place);
        let recorded_calls = calls.lock().unwrap();
        assert_eq!(recorded_calls.len(), 1);
        assert_eq!(recorded_calls[0].0, "settings.desktop_set_layout");
        assert_eq!(recorded_calls[0].1["scope"], expected_scope);

        let (screen_res, _, _, _) =
            run_one(&registry, &port, &notes, &mut stack, "screen", json!({}));
        assert_eq!(screen_res.result["ok"], true);
        assert_eq!(screen_res.result["screen"]["page"], page);
    }
}

#[test]
fn discover_charts_and_tag_shop_tools_work() {
    let asks = Arc::new(Mutex::new(Vec::new()));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let port = UiFakePort {
        view: View::default(),
        slices: Vec::new(),
        asks: asks.clone(),
        calls: calls.clone(),
        responder: Box::new(|_| Ok(VoiceUiAnswer::Ok)),
    };
    let registry = Registry::standard();
    let notes = FakeNotes::default();
    let mut stack = Stack::default();

    let (res, _, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "open_discover_charts",
        json!({ "window": "24h", "play": true }),
    );
    assert_eq!(res.result["ok"], true);

    let (res, _, _, _) = run_one(
        &registry,
        &port,
        &notes,
        &mut stack,
        "open_tag_shop",
        json!({}),
    );
    assert_eq!(res.result["ok"], true);

    let recorded_calls = calls.lock().unwrap();
    assert_eq!(recorded_calls.len(), 2);
    assert_eq!(recorded_calls[0].0, "ui.discover_charts_window");
    assert_eq!(recorded_calls[0].1["window"], "24h");
    assert_eq!(recorded_calls[1].0, "ui.discover_charts_play");
    assert_eq!(recorded_calls[1].1["index"], 0);
}
