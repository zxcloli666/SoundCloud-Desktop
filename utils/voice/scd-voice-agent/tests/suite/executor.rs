use crate::common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use common::port::{Fake, fake};
use scd_voice_agent::{
    Deps, Island, Runner, Shown, Sink, StepKind, StepResult, VoiceIntent, VoiceIsland, VoiceUndo,
};
use serde_json::{Value, json};
use voice_engine::{
    CommandEvent, DecisionEvent, EntityEvent, Outcome, SaidEvent, ScoredEvent, Source,
};

#[derive(Default)]
struct Recorded {
    done: Mutex<Vec<(String, Outcome)>>,
    rereads: Mutex<Vec<String>>,
    reread_ok: AtomicBool,
}

impl Sink for Recorded {
    fn done(&self, id: &str, outcome: Outcome) {
        self.done.lock().unwrap().push((id.to_owned(), outcome));
    }

    fn reread(&self, id: &str) -> bool {
        self.rereads.lock().unwrap().push(id.to_owned());
        self.reread_ok.load(Ordering::SeqCst)
    }
}

struct Rig {
    runner: Runner,
    sink: Arc<Recorded>,
    port: Arc<Fake>,
    started: common::Started,
    _dir: tempfile::TempDir,
}

fn rig(language: sc_settings::Language) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let slots = Arc::new(Mutex::new(None));
    let grab = slots.clone();
    let started = common::start_with(dir.path(), language, move |builder| {
        let island = builder.slice("test.island", VoiceIsland::default());
        let undo = builder.slice("test.undo", None::<VoiceUndo>);
        *grab.lock().unwrap() = Some((island, undo));
        None
    });
    let (island, undo) = slots.lock().unwrap().take().unwrap();
    let island = Island::new(
        island,
        tokio::runtime::Handle::current(),
        Arc::new(|| common::NOW),
        Arc::new(|| {}),
    );
    let sink = Arc::new(Recorded::default());
    let port = fake();
    let runner = Runner::new(Deps {
        port: port.clone(),
        voice: started.voice.clone(),
        island,
        undo: Shown::new(undo),
        sink: sink.clone(),
        source: |_| scd_voice_agent::VoiceSource::Typed,
        chat: None,
    });
    Rig {
        runner,
        sink,
        port,
        started,
        _dir: dir,
    }
}

fn command(id: &str, intent: &'static str, number: Option<u32>) -> CommandEvent {
    CommandEvent {
        id: id.into(),
        source: Source::Typed,
        heard: "слова".into(),
        normalized: "слова".into(),
        intent,
        kind_hint: None,
        number,
        decision: None,
        chatless: false,
        candidates: Vec::new(),
        group: None,
        step: None,
        steps: None,
    }
}

fn step(id: &str, intent: &'static str, group: &str, n: usize) -> CommandEvent {
    CommandEvent {
        group: Some(group.into()),
        step: Some(n),
        steps: Some(2),
        ..command(id, intent, None)
    }
}

fn rows(rig: &Rig) -> Vec<Value> {
    rig.started
        .slice("voice.history")
        .as_array()
        .unwrap()
        .clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_group_is_one_card_one_row_and_one_undo_while_each_step_is_answered() {
    let mut rig = rig(sc_settings::Language::En);
    rig.runner.handle(&step("s1", "pause", "g", 1));
    rig.runner.handle(&step("s2", "volume_up", "g", 2));
    let rows = rows(&rig);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], "g");
    assert_eq!(rows[0]["intents"], json!(["pause", "volume_up"]));
    assert_eq!(rows[0]["label"], "Paused, Volume 60");
    assert_eq!(rows[0]["undoable"], true);
    let island = rig.started.slice("test.island");
    assert_eq!(island["view"]["items"].as_array().unwrap().len(), 2);
    assert_eq!(island["view"]["id"], "g");
    assert_eq!(rig.started.slice("test.undo")["id"], "g");
    let done = rig.sink.done.lock().unwrap();
    assert_eq!(
        done.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
        ["s1", "s2"]
    );
    assert!(done.iter().all(|(_, outcome)| outcome.ok && outcome.undo));
    drop(done);
    assert!(rig.runner.undo_by_id("g"));
    let view = rig.port.view.lock().unwrap().clone();
    assert_eq!((view.playing, view.volume), (true, 50));
    assert_eq!(rows_of(&rig)[0]["undoable"], false);
}

fn rows_of(rig: &Rig) -> Vec<Value> {
    rows(rig)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_newest_row_comes_first_and_the_list_stops_at_sixty() {
    let mut rig = rig(sc_settings::Language::En);
    for n in 0..65 {
        rig.runner
            .handle(&command(&format!("c{n}"), "shuffle_on", None));
    }
    let rows = rows(&rig);
    assert_eq!(rows.len(), 60);
    assert_eq!(rows[0]["id"], "c64");
    assert_eq!(rows[59]["id"], "c5");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_step_waits_for_the_reread_and_goes_on_when_there_is_none() {
    let mut rig = rig(sc_settings::Language::En);
    let cmd = command("r1", "pause", None);
    let refused = || StepResult {
        kind: StepKind::Failed,
        outcome: Outcome {
            speech: "Couldn't do that".into(),
            display: "Couldn't do that".into(),
            ..Outcome::default()
        },
        intent: VoiceIntent::Pause,
        entity: None,
        refusal: Some("busy".into()),
        chat: None,
    };
    rig.sink.reread_ok.store(true, Ordering::SeqCst);
    rig.runner.finish(&cmd, refused());
    assert_eq!(*rig.sink.rereads.lock().unwrap(), ["r1"]);
    assert!(rig.sink.done.lock().unwrap().is_empty());
    assert!(rows(&rig).is_empty());
    assert_eq!(rig.started.slice("test.island")["view"]["kind"], "hidden");

    rig.sink.reread_ok.store(false, Ordering::SeqCst);
    rig.runner.finish(&cmd, refused());
    assert_eq!(rig.sink.done.lock().unwrap().len(), 1);
    assert_eq!(rows(&rig)[0]["result"], "failed");
    assert_eq!(rig.started.slice("test.island")["view"]["kind"], "failed");
}

fn picked(said: Option<SaidEvent>) -> Option<DecisionEvent> {
    Some(DecisionEvent::Act {
        pick: ScoredEvent {
            entity: EntityEvent {
                kind: "artist",
                name: "Muse".into(),
                artist: String::new(),
                popularity: 0,
                id: "7".into(),
            },
            score: 1.0,
            said,
        },
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_done_pick_teaches_the_reading_and_russian_speech_uses_it() {
    let mut rig = rig(sc_settings::Language::Ru);
    let said = SaidEvent {
        name: Some("  мьюз ".into()),
        artist: None,
    };
    let play = CommandEvent {
        decision: picked(Some(said.clone())),
        ..command("p1", "play", None)
    };
    rig.runner.handle(&play);
    let known = rig.started.voice.readings();
    assert_eq!(known.len(), 1);
    assert_eq!(
        (known[0].name.as_str(), known[0].said.as_str()),
        ("muse", "мьюз")
    );
    let again = CommandEvent {
        decision: picked(None),
        ..command("p2", "play", None)
    };
    rig.runner.handle(&again);
    let done = rig.sink.done.lock().unwrap();
    assert_eq!(done[0].1.speech, "Включаю Мьюз");
    assert_eq!(done[0].1.display, "Muse");
    assert_eq!(done[1].1.speech, "Включаю Мьюз");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_step_teaches_nothing_and_english_speech_stays_as_it_is() {
    let mut rig = rig(sc_settings::Language::Ru);
    *rig.port.plays.lock().unwrap() = false;
    let said = SaidEvent {
        name: Some("мьюз".into()),
        artist: None,
    };
    let play = CommandEvent {
        decision: picked(Some(said)),
        ..command("p1", "play", None)
    };
    rig.runner.handle(&play);
    assert!(rig.started.voice.readings().is_empty());

    let mut en = self::rig(sc_settings::Language::En);
    let play = CommandEvent {
        decision: picked(Some(SaidEvent {
            name: Some("мьюз".into()),
            artist: None,
        })),
        ..command("p1", "play", None)
    };
    en.runner.handle(&play);
    assert_eq!(en.sink.done.lock().unwrap()[0].1.speech, "Playing Muse");
    assert_eq!(en.started.voice.readings().len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_same_card_twice_writes_the_card_and_the_undo_once() {
    let mut rig = rig(sc_settings::Language::En);
    let version =
        |rig: &Rig, key: &str| rig.started.app.snapshot(&[key.to_owned()]).slices[0].version;
    rig.runner.handle(&command("n1", "play", None));
    let seen = [version(&rig, "test.island"), version(&rig, "test.undo")];
    let rows_seen = version(&rig, "voice.history");
    rig.runner.handle(&command("n2", "play", None));
    let now = [version(&rig, "test.island"), version(&rig, "test.undo")];
    assert_eq!(seen, now);
    assert_eq!(version(&rig, "voice.history"), rows_seen + 1);
    assert_eq!(rig.sink.done.lock().unwrap().len(), 2);
    assert_eq!(rows(&rig)[0]["result"], "not_found");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_question_shows_the_ask_card_and_is_not_answered_to_the_engine() {
    let mut rig = rig(sc_settings::Language::En);
    let scored = |name: &str| ScoredEvent {
        entity: EntityEvent {
            kind: "artist",
            name: name.into(),
            artist: String::new(),
            popularity: 0,
            id: name.into(),
        },
        score: 0.5,
        said: None,
    };
    let ask = CommandEvent {
        decision: Some(DecisionEvent::Ask {
            first: scored("One"),
            second: Some(scored("Two")),
        }),
        ..command("q1", "play", None)
    };
    rig.runner.handle(&ask);
    let island = rig.started.slice("test.island");
    assert_eq!(island["view"]["kind"], "asking");
    assert_eq!(island["view"]["first"]["name"], "One");
    assert_eq!(island["view"]["second"]["name"], "Two");
    assert!(rig.sink.done.lock().unwrap().is_empty());
    assert_eq!(rows(&rig)[0]["result"], "asked");
}
