use crate::common;

use common::port::{Fake, fake, track};
use common::tools::{FakeNotes, run_one};
use std::sync::Mutex;

use scd_voice_agent::{NOTE_MAX, NOTES_CAP, Port, Registry, Stack, View};
use serde_json::{Value, json};
#[test]
fn tools_that_need_a_track_fail_when_idle_and_missing_methods_hide_tools() {
    let idle = Fake {
        calls: Mutex::default(),
        view: Mutex::new(View::default()),
        plays: Mutex::new(true),
    };
    let registry = Registry::standard();
    let notes = FakeNotes::default();
    let mut stack = Stack::default();
    for (name, args) in [
        ("pause", json!({})),
        ("like", json!({ "on": true })),
        ("seek", json!({ "mode": "forward", "seconds": 5 })),
        ("play_similar", json!({})),
    ] {
        let (ran, ..) = run_one(&registry, &idle, &notes, &mut stack, name, args);
        assert_eq!(
            ran.result,
            json!({ "ok": false, "reason": "nothing_playing" }),
            "{name}"
        );
        assert!(ran.returns);
    }
    assert!(idle.calls().is_empty());

    struct NoSpeed(Fake);
    impl Port for NoSpeed {
        fn view(&self) -> View {
            self.0.view()
        }
        fn saved(&self) -> Option<sc_player::SavedQueue> {
            None
        }
        fn restore(&self, _: sc_player::SavedQueue, _: bool) {}
        fn has(&self, method: &str) -> bool {
            method != "player.set_rate"
        }
        fn call(&self, method: &str, args: Value) -> Result<Value, String> {
            self.0.call(method, args)
        }
        fn enqueue(&self, key: Value) -> bool {
            self.0.enqueue(key)
        }
    }
    let filtered = Registry::for_port(&NoSpeed(Fake {
        calls: Mutex::default(),
        view: Mutex::new(View {
            track: Some(track(1)),
            ..View::default()
        }),
        plays: Mutex::new(true),
    }));
    assert!(!filtered.names().contains(&"speed"));
    assert!(filtered.names().contains(&"pause"));
}

#[test]
fn talk_and_memory_tools_mark_turn_and_enforce_note_caps() {
    let registry = Registry::standard();
    let port = fake();
    let notes = FakeNotes::default();
    let mut stack = Stack::default();

    let (ran, _, ask, talk) = run_one(&registry, &*port, &notes, &mut stack, "ask_user", json!({}));
    assert_eq!(ran.result, json!({ "ok": true }));
    assert!(!ran.returns);
    assert!(ask);
    assert_eq!(talk, None);

    let (ran, _, _, talk) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "talk_mode",
        json!({ "on": true }),
    );
    assert_eq!(ran.result, json!({ "ok": true }));
    assert_eq!(talk, Some(true));

    let (ran, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "remember",
        json!({ "note": "  Любит   джаз. " }),
    );
    assert_eq!(ran.result, json!({ "ok": true }));
    assert_eq!(notes.list(), ["Любит джаз."]);

    let (ran, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "remember",
        json!({ "note": "любит джаз" }),
    );
    assert_eq!(ran.result, json!({ "ok": true }));
    assert_eq!(notes.list(), ["любит джаз"]);

    let long = "я".repeat(NOTE_MAX + 50);
    let _ = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "remember",
        json!({ "note": long }),
    );
    assert_eq!(notes.list()[1].chars().count(), NOTE_MAX);

    let (ran, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "forget",
        json!({ "note": "джаз" }),
    );
    assert_eq!(ran.result, json!({ "ok": true }));
    assert_eq!(notes.list().len(), 1);

    *notes.0.lock().unwrap() = vec!["Любит джаз".into(), "Любит рок".into(), "Зовут Аня".into()];
    let (amb, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "forget",
        json!({ "note": "любит" }),
    );
    assert_eq!(amb.result, json!({ "ok": false, "reason": "ambiguous" }));
    assert!(amb.returns);
    let (short, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "forget",
        json!({ "note": "а" }),
    );
    assert_eq!(short.result, json!({ "ok": false, "reason": "not_found" }));

    *notes.0.lock().unwrap() = (0..NOTES_CAP).map(|i| format!("факт {i}")).collect();
    let (full, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "remember",
        json!({ "note": "ещё один" }),
    );
    assert_eq!(full.result, json!({ "ok": false, "reason": "full" }));
    assert!(full.returns);
    assert_eq!(notes.list().len(), NOTES_CAP);
}
