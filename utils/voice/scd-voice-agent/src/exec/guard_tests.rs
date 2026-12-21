use serde_json::json;
use voice_engine::DecisionEvent;

use super::execute::{Context, StepKind, TARGETS, execute};
use super::fake::{Fake, act, command, entity, playing_view};
use super::undo::Stack;
use super::view::View;
use crate::types::VoiceLanguage;

fn run(
    fake: &Fake,
    stack: &mut Stack,
    intent: &'static str,
    number: Option<u32>,
) -> super::StepResult {
    let mut ctx = Context {
        language: VoiceLanguage::En,
        address: None,
        now: 1000,
        stack,
        chat: None,
        refused: None,
    };
    execute(&command(intent, number, None), fake, &mut ctx)
}

#[test]
fn an_entity_plays_by_its_kind() {
    let table = [
        (
            entity("artist", "77", "Кино", ""),
            json!({"list": "artist_tracks", "id": "77", "role": "primary", "sort": "popular"}),
        ),
        (
            entity("album", "5", "Альбом", "Кино"),
            json!({"list": "album", "id": "5"}),
        ),
        (
            entity("playlist", "8", "Микс", ""),
            json!({"list": "playlist_tracks", "urn": "soundcloud:playlists:8"}),
        ),
        (
            entity("track", "123", "Песня", "Кино"),
            json!({"list": "track", "urn": "soundcloud:tracks:123"}),
        ),
        (
            entity("track", "soundcloud:tracks:124", "Песня", "Кино"),
            json!({"list": "track", "urn": "soundcloud:tracks:124"}),
        ),
    ];
    for (picked, key) in table {
        let fake = Fake::new(View::default());
        let mut stack = Stack::default();
        let mut ctx = Context {
            language: VoiceLanguage::Ru,
            address: None,
            now: 1000,
            stack: &mut stack,
            chat: None,
            refused: None,
        };
        let res = execute(
            &command("play", None, Some(act(picked.clone()))),
            &fake,
            &mut ctx,
        );
        assert_eq!(res.kind, StepKind::Done);
        assert_eq!(res.entity, Some(picked));
        assert!(res.outcome.undo);
        assert_eq!(
            fake.calls(),
            vec![("library.play".to_owned(), json!({"key": key}))]
        );
    }
}

#[test]
fn queue_add_hands_the_key_to_core_playing_or_idle() {
    let picked = entity("album", "5", "Альбом", "Кино");
    let key = json!({"list": "album", "id": "5"});
    let mut stack = Stack::default();
    let mut ctx = Context {
        language: VoiceLanguage::En,
        address: None,
        now: 1000,
        stack: &mut stack,
        chat: None,
        refused: None,
    };
    let fake = Fake::new(playing_view());
    let res = execute(
        &command("queue_add", None, Some(act(picked.clone()))),
        &fake,
        &mut ctx,
    );
    assert_eq!(res.kind, StepKind::Done);
    assert_eq!(*fake.enqueued.lock().unwrap(), vec![key.clone()]);
    assert!(fake.calls().is_empty());
    assert!(res.outcome.speech.contains("queue"));

    let idle = Fake::new(View::default());
    execute(
        &command("queue_add", None, Some(act(picked))),
        &idle,
        &mut ctx,
    );
    assert_eq!(*idle.enqueued.lock().unwrap(), vec![key]);
    assert!(idle.calls().is_empty());
}

#[test]
fn without_a_pick_the_entity_intents_are_not_found() {
    let fake = Fake::new(playing_view());
    for intent in ["play", "queue_add"] {
        let res = run(&fake, &mut Stack::default(), intent, None);
        assert_eq!(res.kind, StepKind::NotFound);
        assert!(res.outcome.display.contains("слова"));
    }
    assert!(fake.calls().is_empty());
}

#[test]
fn nothing_playing_stops_the_commands_that_need_a_track() {
    for intent in [
        "pause",
        "resume",
        "stop",
        "next",
        "previous",
        "seek_forward",
        "seek_backward",
        "seek_to",
        "like",
        "unlike",
        "play_similar",
        "now_playing",
    ] {
        let fake = Fake::new(View::default());
        let res = run(&fake, &mut Stack::default(), intent, Some(5));
        assert_eq!(res.kind, StepKind::Failed, "{intent}");
        assert!(
            res.outcome.speech.contains("Nothing is playing"),
            "{intent}"
        );
        assert!(fake.calls().is_empty(), "{intent}");
    }
}

#[test]
fn a_failed_call_is_a_failed_step_and_leaves_no_undo() {
    let mut stack = Stack::default();
    let fake = Fake::new(playing_view());
    fake.missing.lock().unwrap().insert("player.pause".into());
    let res = run(&fake, &mut stack, "pause", None);
    assert_eq!(res.kind, StepKind::Failed);
    assert!(!res.outcome.undo);
    assert!(stack.is_empty());

    let fake = Fake::new(playing_view());
    *fake.plays.lock().unwrap() = false;
    let res = run(&fake, &mut stack, "play_likes", None);
    assert_eq!(res.kind, StepKind::Failed);
    assert!(stack.is_empty());
    let res = run(&fake, &mut stack, "seek_to", None);
    assert_eq!(res.kind, StepKind::Failed);
}

#[test]
fn help_names_the_commands_and_none_is_ignored() {
    let fake = Fake::new(View::default());
    let help = run(&fake, &mut Stack::default(), "help", None);
    assert_eq!(help.kind, StepKind::Done);
    assert!(help.outcome.speech.starts_with("Say:"));
    let none = run(&fake, &mut Stack::default(), "none", None);
    assert_eq!(none.kind, StepKind::Ignored);
    assert_eq!(none.outcome.display, "слова");
    assert!(none.outcome.speech.is_empty());
    assert!(!none.outcome.ok);
}

#[test]
fn now_playing_names_the_track() {
    let fake = Fake::new(playing_view());
    let res = run(&fake, &mut Stack::default(), "now_playing", None);
    assert_eq!(res.outcome.speech, "This is Title 1 by Artist 1");
    assert!(!res.outcome.undo);
}

#[test]
fn a_question_asks_with_one_or_two_names() {
    let fake = Fake::new(View::default());
    let scored = |name: &str| voice_engine::ScoredEvent {
        entity: entity("artist", "1", name, ""),
        score: 0.5,
        said: None,
    };
    let two = DecisionEvent::Ask {
        first: scored("Моя"),
        second: Some(scored("Твоя")),
    };
    let one = DecisionEvent::Ask {
        first: scored("Моя"),
        second: None,
    };
    let mut stack = Stack::default();
    let mut ctx = Context {
        language: VoiceLanguage::En,
        address: None,
        now: 0,
        stack: &mut stack,
        chat: None,
        refused: None,
    };
    let res = execute(&command("play", None, Some(two)), &fake, &mut ctx);
    assert_eq!(res.kind, StepKind::Ask);
    assert_eq!(res.outcome.speech, "Моя or Твоя?");
    let res = execute(&command("play", None, Some(one)), &fake, &mut ctx);
    assert_eq!(res.outcome.speech, "Play Моя?");
    assert!(fake.calls().is_empty());
}

#[test]
fn every_target_is_named_once() {
    let mut seen = std::collections::HashSet::new();
    assert!(TARGETS.iter().all(|name| seen.insert(*name)));
}
