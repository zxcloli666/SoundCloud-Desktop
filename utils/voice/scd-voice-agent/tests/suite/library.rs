use crate::common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::port::fake;
use common::rig::{Plan, Rig, eventually_for, rig};
use sc_model::{Track, User};
use scd_voice_agent::{Answer, Later, Lists, Port, Said, Source, VoiceLanguage};
use serde_json::{Value, json};

fn track(n: u32, title: &str, artist: &str) -> Track {
    serde_json::from_value(json!({
        "id": n, "urn": format!("soundcloud:tracks:{n}"), "title": title,
        "user": {"id": 1, "urn": "soundcloud:users:1", "username": artist}
    }))
    .unwrap()
}

fn user(name: &str) -> User {
    serde_json::from_value(json!({"id": 5, "urn": "soundcloud:users:5", "username": name})).unwrap()
}

struct Fed {
    lists: Mutex<Lists>,
    reads: AtomicUsize,
    asked: Mutex<Vec<(VoiceLanguage, Vec<String>)>>,
    answers: Mutex<Vec<Answer>>,
}

impl Fed {
    fn new(lists: Lists, answers: Vec<Answer>) -> Arc<Self> {
        Arc::new(Self {
            lists: Mutex::new(lists),
            reads: AtomicUsize::new(0),
            asked: Mutex::default(),
            answers: Mutex::new(answers),
        })
    }
}

impl Source for Fed {
    fn lists(&self) -> Later<'_, Option<Lists>> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let lists = self.lists.lock().unwrap().clone();
        Box::pin(async move { Some(lists) })
    }

    fn ask(&self, language: VoiceLanguage, names: Vec<String>) -> Later<'_, Option<Answer>> {
        self.asked.lock().unwrap().push((language, names));
        let mut answers = self.answers.lock().unwrap();
        let answer = (!answers.is_empty()).then(|| answers.remove(0));
        Box::pin(async move { answer })
    }
}

fn lists() -> Lists {
    Lists {
        liked: vec![
            track(1, "Uprising", "Muse"),
            track(2, "Песня", "Кино"),
            track(3, "Hysteria", "Muse"),
        ],
        superliked: vec![track(4, "Starlight", "Muse")],
        followed: vec![user("Pink")],
    }
}

fn answer() -> Answer {
    Answer {
        readings: vec![
            Said {
                name: "Muse".into(),
                said: vec!["мьюз".into()],
            },
            Said {
                name: "Uprising".into(),
                said: vec!["апрайзинг".into()],
            },
        ],
        left: 0,
    }
}

fn plan(source: Arc<Fed>) -> Plan {
    let port: Arc<dyn Port> = fake();
    Plan {
        bind: Some((port, source)),
        ..Plan::default()
    }
}

async fn enable(rig: &Rig) {
    rig.call("voice.patch", json!({"enabled": true}))
        .await
        .unwrap();
}

fn boosts(rig: &Rig) -> Value {
    rig.slice("voice.config")["boosts"].clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_owned_names_become_boosts_and_the_names_are_asked_once() {
    let source = Fed::new(lists(), vec![answer()]);
    let rig = rig(plan(source.clone()));
    enable(&rig).await;
    eventually_for("spoken names", 30, || {
        !boosts(&rig)["spoken"].as_array().unwrap().is_empty()
    })
    .await;
    let boosts = boosts(&rig);
    assert_eq!(boosts["artists"], json!(["Muse", "Кино", "Pink"]));
    assert_eq!(boosts["spoken"], json!(["мьюз", "Кино"]));
    let asked = source.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, VoiceLanguage::Ru);
    assert_eq!(
        asked[0].1,
        ["Muse", "Pink", "Starlight", "Uprising", "Hysteria"]
    );
    assert_eq!(source.reads.load(Ordering::SeqCst), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nothing_is_read_before_the_user_is_signed_in_and_the_voice_is_on() {
    let source = Fed::new(lists(), Vec::new());
    let rig = rig(plan(source.clone()));
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(source.reads.load(Ordering::SeqCst), 0);
    enable(&rig).await;
    eventually_for("read", 30, || source.reads.load(Ordering::SeqCst) == 1).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_growing_epoch_rereads_after_the_settle_and_one_burst_reads_once() {
    let source = Fed::new(lists(), Vec::new());
    let rig = rig(plan(source.clone()));
    enable(&rig).await;
    eventually_for("first read", 30, || {
        source.reads.load(Ordering::SeqCst) == 1
    })
    .await;
    for epoch in 1..=3 {
        rig.owned.set(json!({"epoch": epoch}));
    }
    eventually_for("second read", 30, || {
        source.reads.load(Ordering::SeqCst) == 2
    })
    .await;
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert_eq!(source.reads.load(Ordering::SeqCst), 2);
    rig.owned.set(json!({"epoch": 0}));
    eventually_for("third read", 30, || {
        source.reads.load(Ordering::SeqCst) == 3
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_learned_reading_is_a_spoken_name_and_the_resolver_has_the_library() {
    let source = Fed::new(lists(), vec![answer()]);
    let rig = rig(plan(source.clone()));
    rig.started
        .voice
        .learn_readings(&[("Pink".into(), "пинк".into())]);
    enable(&rig).await;
    eventually_for("spoken", 30, || {
        boosts(&rig)["spoken"]
            .as_array()
            .is_some_and(|names| names.first() == Some(&json!("пинк")))
    })
    .await;
    assert_eq!(rig.link().library.read().unwrap().len(), 4);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failed_read_leaves_the_boosts_alone() {
    struct Down;
    impl Source for Down {
        fn lists(&self) -> Later<'_, Option<Lists>> {
            Box::pin(async { None })
        }

        fn ask(&self, _: VoiceLanguage, _: Vec<String>) -> Later<'_, Option<Answer>> {
            Box::pin(async { None })
        }
    }
    let port: Arc<dyn Port> = fake();
    let rig = rig(Plan {
        bind: Some((port, Arc::new(Down))),
        ..Plan::default()
    });
    enable(&rig).await;
    tokio::time::sleep(Duration::from_millis(800)).await;
    assert_eq!(boosts(&rig)["artists"], json!([]));
    assert!(rig.link().library.read().unwrap().is_empty());
}
