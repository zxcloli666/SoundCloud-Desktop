use serde_json::json;

use super::execute::{Context, StepKind, execute};
use super::fake::{Fake, command, playing_view};
use super::port::Port;
use super::undo::{STACK_CAP, Stack, Step, TTL_MS, scope_of};
use super::view::View;
use crate::history::VoiceIntent;
use crate::types::VoiceLanguage;

fn go(
    fake: &Fake,
    stack: &mut Stack,
    now: i64,
    intent: &'static str,
    group: Option<&str>,
) -> super::StepResult {
    let mut ctx = Context {
        language: VoiceLanguage::En,
        address: None,
        now,
        stack,
        chat: None,
        refused: None,
    };
    let mut cmd = command(intent, Some(20), None);
    cmd.group = group.map(str::to_owned);
    execute(&cmd, fake, &mut ctx)
}

#[test]
fn a_volume_change_is_undone_to_the_old_volume() {
    let fake = Fake::new(playing_view());
    let mut stack = Stack::default();
    let done = go(&fake, &mut stack, 1000, "volume_set", None);
    assert!(done.outcome.undo);
    assert_eq!(fake.view().volume, 20);
    let undone = go(&fake, &mut stack, 2000, "undo", None);
    assert_eq!(undone.kind, StepKind::Done);
    assert_eq!(fake.view().volume, 50);
    assert!(stack.is_empty());
    let again = go(&fake, &mut stack, 3000, "undo", None);
    assert_eq!(again.kind, StepKind::Failed);
    assert!(again.outcome.speech.contains("Nothing to undo"));
}

#[test]
fn a_group_is_one_entry_undone_together() {
    let fake = Fake::new(playing_view());
    let mut stack = Stack::default();
    go(&fake, &mut stack, 1000, "volume_set", Some("g"));
    go(&fake, &mut stack, 1000, "pause", Some("g"));
    go(&fake, &mut stack, 1000, "repeat_all", Some("g"));
    assert_eq!(stack.len(), 1);
    go(&fake, &mut stack, 2000, "undo", None);
    let view = fake.view();
    assert_eq!((view.volume, view.playing), (50, true));
    assert_eq!(view.repeat, super::view::Repeat::Off);
    let methods: Vec<String> = fake.calls().into_iter().map(|(m, _)| m).collect();
    assert_eq!(
        methods,
        [
            "player.set_volume",
            "player.pause",
            "player.set_repeat",
            "player.set_repeat",
            "player.resume",
            "player.set_volume"
        ]
    );
}

#[test]
fn the_entry_expires_after_thirty_minutes() {
    let fake = Fake::new(playing_view());
    let mut stack = Stack::default();
    go(&fake, &mut stack, 1000, "mute", None);
    let late = go(&fake, &mut stack, 1000 + TTL_MS + 1, "undo", None);
    assert_eq!(late.kind, StepKind::Failed);
    assert_eq!(fake.view().volume, 0);
}

#[test]
fn a_change_made_by_hand_blocks_the_undo() {
    let fake = Fake::new(playing_view());
    let mut stack = Stack::default();
    go(&fake, &mut stack, 1000, "volume_set", None);
    fake.view.lock().unwrap().volume = 77;
    assert!(!stack.valid("c1", 1500, &fake.view()));
    let res = go(&fake, &mut stack, 1500, "undo", None);
    assert_eq!(res.kind, StepKind::Failed);
    assert_eq!(fake.view().volume, 77);
}

#[test]
fn the_stack_keeps_the_last_twenty() {
    let fake = Fake::new(playing_view());
    let mut stack = Stack::default();
    for n in 0..STACK_CAP + 5 {
        let mut cmd = command("shuffle_on", None, None);
        cmd.id = format!("c{n}");
        let mut ctx = Context {
            language: VoiceLanguage::En,
            address: None,
            now: 1000,
            stack: &mut stack,
            chat: None,
            refused: None,
        };
        execute(&cmd, &fake, &mut ctx);
    }
    assert_eq!(stack.len(), STACK_CAP);
    assert!(stack.take("c0").is_none());
    assert!(stack.take("c5").is_some());
}

#[test]
fn like_is_undone_by_the_old_flag() {
    let fake = Fake::new(playing_view());
    let mut stack = Stack::default();
    go(&fake, &mut stack, 1000, "like", None);
    assert!(fake.view().liked);
    go(&fake, &mut stack, 1100, "undo", None);
    assert!(!fake.view().liked);
    assert_eq!(
        fake.calls()[1].1,
        json!({"urn": "soundcloud:tracks:1", "on": false})
    );
}

#[test]
fn a_queue_add_holds_while_the_added_tracks_stay() {
    let fake = Fake::new(playing_view());
    let mut stack = Stack::default();
    let picked = super::fake::entity("album", "5", "A", "B");
    let mut ctx = Context {
        language: VoiceLanguage::En,
        address: None,
        now: 1000,
        stack: &mut stack,
        chat: None,
        refused: None,
    };
    execute(
        &command("queue_add", None, Some(super::fake::act(picked))),
        &fake,
        &mut ctx,
    );
    assert!(stack.valid("c1", 1100, &fake.view()));
    fake.view.lock().unwrap().queue.clear();
    assert!(!stack.valid("c1", 1100, &fake.view()));
}

#[test]
fn every_intent_has_its_scopes() {
    use VoiceIntent::*;
    for intent in [NowPlaying, Undo, Help, None] {
        assert!(scope_of(intent).is_empty());
    }
    for intent in [
        Play, Pause, SeekTo, Mute, Like, ShuffleOn, RepeatOff, QueueAdd, PlayWave,
    ] {
        assert_eq!(scope_of(intent).len(), 1);
    }
    let step = Step {
        scope: scope_of(Pause),
        before: View::default(),
        after: View::default(),
        saved: Option::None,
    };
    let mut stack = Stack::default();
    stack.push("x", step, 0);
    assert!(stack.top_valid(0, &View::default()).is_none());
}
