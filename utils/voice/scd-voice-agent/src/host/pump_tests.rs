#[path = "pump_tests_rig.rs"]
mod rig;

use std::time::{Duration, Instant};

use rig::build_pump_rig;
use sc_app::Change;
use voice_engine::{CommandEvent, Event, PartialEvent, Source, State, StateEvent, WakeEvent};

use crate::island::VoiceIslandView;

async fn wait_until(what: &str, mut check: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(15);
    while !check() {
        assert!(Instant::now() < until, "never happened: {what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn partial_events_are_throttled_flushed_and_reveal_follow_island() {
    let rig = build_pump_rig(Duration::from_secs(5));
    rig.send(Event::State(StateEvent {
        state: State::Listening,
        source: Source::Button,
        input: Some("mic".into()),
        follow: false,
        talking: false,
    }));
    wait_until("listening state", || {
        rig.slice("voice.state")["phase"] == "listening"
    })
    .await;

    let mut bus = rig.app.store().bus().subscribe();
    for text in ["в", "вк", "вкл", "вклю", "включи кино"] {
        rig.send(Event::Partial(PartialEvent { text: text.into() }));
    }
    wait_until("final partial flushed after 100 ms", || {
        rig.slice("voice.heard")["partial"] == "включи кино"
    })
    .await;
    let mut partials = Vec::new();
    while let Ok(change) = bus.try_recv() {
        if let Change::Slice(slice) = change
            && slice.key.as_ref() == "voice.heard"
        {
            partials.push(
                slice.value["partial"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            );
        }
    }
    assert_eq!(partials, vec!["в", "включи кино"]);

    rig.link.island.set(VoiceIslandView::Done {
        id: "d1".into(),
        heard: "пауза".into(),
        items: Vec::new(),
        undo: false,
        at: 1_764_100_000_000,
    });
    rig.send(Event::State(StateEvent {
        state: State::Listening,
        source: Source::Button,
        input: Some("mic".into()),
        follow: true,
        talking: false,
    }));
    wait_until("follow state", || {
        rig.slice("voice.state")["follow"] == true
    })
    .await;
    rig.send(Event::Partial(PartialEvent {
        text: "следующий".into(),
    }));
    wait_until("follow partial reveals listening island", || {
        rig.slice("voice.island")["view"]["kind"] == "listening"
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wake_event_through_pump_records_confirmed_and_false_wakes() {
    let rig = build_pump_rig(Duration::from_millis(80));
    rig.send(Event::Wake(WakeEvent {
        phrase: "лоля".into(),
    }));
    rig.send(Event::Command(Box::new(CommandEvent {
        id: "cmd-1".into(),
        source: Source::Wake,
        heard: "пауза".into(),
        normalized: "пауза".into(),
        intent: "pause",
        kind_hint: None,
        number: None,
        decision: None,
        chatless: false,
        candidates: Vec::new(),
        group: None,
        step: None,
        steps: None,
    })));
    wait_until("confirmed wake recorded", || {
        rig.slice("voice.wake")["hours"][23]["ok"] == 1
    })
    .await;
    assert_eq!(rig.slice("voice.wake")["false_today"], 0);

    rig.send(Event::Wake(WakeEvent {
        phrase: "лоля".into(),
    }));
    wait_until("false wake recorded on timeout", || {
        rig.slice("voice.wake")["false_today"] == 1
            && rig.slice("voice.wake")["hours"][23]["bad"] == 1
    })
    .await;
    assert_eq!(rig.slice("voice.wake")["hours"][23]["ok"], 1);
}
