mod common;

use std::sync::Arc;
use std::time::Duration;

use common::{NoopOpener, NoopWindow};
use sc_app::{App, Config, NoPicker, Ports};
use scd_voice_agent::{
    CONTROLS_SHOWN, SAME_LABEL_SHOWN, SCREEN_BYTES, TRACKS_SHOWN, UI_EVENT, UI_TIMEOUT, UiPort,
    UiPortError, VoiceControlRole, VoiceItemKind, VoiceScreen, VoiceScreenControl, VoiceScreenRow,
    VoiceScroll, VoiceSoundView, VoiceUiAnswer, VoiceUiAsk, VoiceUiPanel, VoiceUiRequest,
    clamp_screen,
};
use tokio::runtime::Handle;

fn test_builder(dir: &std::path::Path) -> sc_app::Builder {
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.to_path_buf(),
        cache_dir: dir.join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    App::builder(config, Handle::current(), ports)
}

#[tokio::test]
async fn ui_port_ask_and_answer_roundtrip_for_all_asks() {
    let dir = tempfile::tempdir().unwrap();
    let mut builder = test_builder(dir.path());
    let ui = UiPort::new(builder.event(UI_EVENT));
    let app = builder.build();
    let mut events = app.store().bus().subscribe_events();

    let asks = vec![
        VoiceUiAsk::Screen,
        VoiceUiAsk::Press {
            target: "c1".into(),
        },
        VoiceUiAsk::Type {
            target: "c2".into(),
            text: "synthwave".into(),
            submit: true,
        },
        VoiceUiAsk::Scroll {
            to: VoiceScroll::Down,
        },
        VoiceUiAsk::OpenItem {
            item: VoiceItemKind::Track,
            id: "soundcloud:tracks:42".into(),
        },
        VoiceUiAsk::PlayScreen { n: 2 },
        VoiceUiAsk::Navigate {
            to: "/settings".into(),
            query: None,
            section: Some("voice".into()),
        },
        VoiceUiAsk::OpenPanel {
            panel: VoiceUiPanel::Sound,
            open: true,
            view: Some(VoiceSoundView::Equalizer),
        },
        VoiceUiAsk::Buttons,
    ];

    for ask in asks {
        let port = ui.clone();
        let expected = ask.clone();
        let waiter = tokio::spawn(async move { port.ask(ask).await });
        let event = events.recv().await.unwrap();
        assert_eq!(event.name.as_ref(), UI_EVENT);
        let req: VoiceUiRequest = serde_json::from_value((*event.payload).clone()).unwrap();
        assert_eq!(req.ask, expected);
        assert!(ui.answer(&req.id, VoiceUiAnswer::Ok));
        assert!(!ui.answer(&req.id, VoiceUiAnswer::Ok));
        assert_eq!(waiter.await.unwrap(), Ok(VoiceUiAnswer::Ok));
    }
    assert_eq!(ui.pending_count(), 0);
}

#[tokio::test(start_paused = true)]
async fn ui_port_times_out_at_3s_and_cleans_pending() {
    let dir = tempfile::tempdir().unwrap();
    let mut builder = test_builder(dir.path());
    let ui = UiPort::new(builder.event(UI_EVENT));
    let app = builder.build();
    let mut events = app.store().bus().subscribe_events();

    let port = ui.clone();
    let waiter = tokio::spawn(async move { port.ask(VoiceUiAsk::Screen).await });
    let event = events.recv().await.unwrap();
    let req: VoiceUiRequest = serde_json::from_value((*event.payload).clone()).unwrap();
    assert_eq!(ui.pending_count(), 1);

    tokio::time::advance(UI_TIMEOUT + Duration::from_millis(10)).await;
    assert_eq!(waiter.await.unwrap(), Err(UiPortError::Timeout));
    assert_eq!(ui.pending_count(), 0);
    assert!(!ui.answer(&req.id, VoiceUiAnswer::Ok));
}

#[test]
fn clamp_screen_enforces_tracks_controls_duplicates_and_5kib_cap() {
    let tracks: Vec<VoiceScreenRow> = (1..=35)
        .map(|i| VoiceScreenRow {
            n: i + 100,
            title: format!("Track {i} {}", "x".repeat(80)),
            artist: format!("Artist {i} {}", "y".repeat(60)),
            id: format!("soundcloud:tracks:{i}"),
            playing: (i == 1).then_some(true),
        })
        .collect();
    let mut controls: Vec<VoiceScreenControl> = (1..=55)
        .map(|i| VoiceScreenControl {
            target: format!("c{i}"),
            role: VoiceControlRole::Button,
            label: format!("Control {i} {}", "z".repeat(60)),
            value: Some(format!("Val {i} {}", "v".repeat(60))),
            on: None,
            current: None,
        })
        .collect();
    for dup in 0..5 {
        controls.insert(
            dup,
            VoiceScreenControl {
                target: format!("d{dup}"),
                role: VoiceControlRole::Button,
                label: "Like".into(),
                value: None,
                on: None,
                current: None,
            },
        );
    }

    let clamped = clamp_screen(
        VoiceScreen {
            page: "library".into(),
            title: "T".repeat(120),
            dialog: None,
            tracks,
            controls,
            more_below: true,
        },
        SCREEN_BYTES,
    );

    assert!(clamped.tracks.len() <= TRACKS_SHOWN);
    assert!(clamped.controls.len() <= CONTROLS_SHOWN);
    let likes = clamped
        .controls
        .iter()
        .filter(|c| c.label.eq_ignore_ascii_case("like"))
        .count();
    assert_eq!(likes, SAME_LABEL_SHOWN);
    for (idx, row) in clamped.tracks.iter().enumerate() {
        assert_eq!(row.n, (idx + 1) as u32);
        assert!(row.title.chars().count() <= 60);
        assert!(row.artist.chars().count() <= 40);
    }
    for control in &clamped.controls {
        assert!(control.label.chars().count() <= 48);
        if let Some(val) = &control.value {
            assert!(val.chars().count() <= 40);
        }
    }
    let bytes = serde_json::to_vec(&clamped).unwrap().len();
    assert!(bytes <= SCREEN_BYTES, "bytes {bytes} > {SCREEN_BYTES}");

    let tiny = clamp_screen(clamped.clone(), 400);
    assert!(serde_json::to_vec(&tiny).unwrap().len() <= 400);
}
