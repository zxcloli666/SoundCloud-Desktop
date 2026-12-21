use serde_json::json;

use super::execute::{Context, StepKind, execute};
use super::fake::{Fake, command, playing_view};
use super::undo::Stack;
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
fn every_intent_reaches_its_method() {
    let table = [
        ("pause", None, "player.pause", json!(null)),
        ("stop", None, "player.pause", json!(null)),
        ("resume", None, "player.resume", json!(null)),
        ("next", None, "player.next", json!(null)),
        ("previous", None, "player.prev", json!(null)),
        ("seek_forward", None, "player.seek", json!({"pos": 52.0})),
        (
            "seek_forward",
            Some(30),
            "player.seek",
            json!({"pos": 72.0}),
        ),
        ("seek_backward", None, "player.seek", json!({"pos": 32.0})),
        (
            "seek_backward",
            Some(100),
            "player.seek",
            json!({"pos": 0.0}),
        ),
        ("seek_to", Some(90), "player.seek", json!({"pos": 90.0})),
        (
            "volume_set",
            Some(30),
            "player.set_volume",
            json!({"volume": 30.0}),
        ),
        (
            "volume_set",
            Some(500),
            "player.set_volume",
            json!({"volume": 200.0}),
        ),
        (
            "volume_up",
            None,
            "player.set_volume",
            json!({"volume": 60.0}),
        ),
        (
            "volume_up",
            Some(200),
            "player.set_volume",
            json!({"volume": 200.0}),
        ),
        (
            "volume_down",
            None,
            "player.set_volume",
            json!({"volume": 40.0}),
        ),
        (
            "volume_down",
            Some(80),
            "player.set_volume",
            json!({"volume": 0.0}),
        ),
        ("mute", None, "player.set_volume", json!({"volume": 0.0})),
        (
            "like",
            None,
            "library.like",
            json!({"urn": "soundcloud:tracks:1", "on": true}),
        ),
        (
            "shuffle_on",
            None,
            "player.set_shuffle",
            json!({"on": true}),
        ),
        (
            "shuffle_off",
            None,
            "player.set_shuffle",
            json!({"on": false}),
        ),
        (
            "repeat_one",
            None,
            "player.set_repeat",
            json!({"mode": "one"}),
        ),
        (
            "repeat_all",
            None,
            "player.set_repeat",
            json!({"mode": "all"}),
        ),
        (
            "repeat_off",
            None,
            "player.set_repeat",
            json!({"mode": "off"}),
        ),
        (
            "play_likes",
            None,
            "library.play",
            json!({"key": {"list": "likes"}}),
        ),
        (
            "play_wave",
            None,
            "library.play",
            json!({"key": {"list": "home_wave"}}),
        ),
        (
            "play_similar",
            None,
            "library.play",
            json!({"key": {"list": "similar_wave", "urn": "soundcloud:tracks:1"}}),
        ),
    ];
    for (intent, number, method, args) in table {
        let fake = Fake::new(playing_view());
        let res = run(&fake, &mut Stack::default(), intent, number);
        assert_eq!(res.kind, StepKind::Done, "{intent}");
        assert!(
            res.outcome.ok && !res.outcome.display.is_empty(),
            "{intent}"
        );
        assert_eq!(
            fake.calls(),
            vec![(method.to_owned(), args)],
            "{intent} {number:?}"
        );
    }
}

#[test]
fn unlike_and_unmute_only_act_when_needed() {
    let mut view = playing_view();
    view.liked = true;
    let fake = Fake::new(view);
    run(&fake, &mut Stack::default(), "unlike", None);
    assert_eq!(
        fake.calls()[0].1,
        json!({"urn": "soundcloud:tracks:1", "on": false})
    );

    let fake = Fake::new(playing_view());
    run(&fake, &mut Stack::default(), "like", None);
    run(&fake, &mut Stack::default(), "like", None);
    assert_eq!(fake.calls().len(), 1);

    let fake = Fake::new(playing_view());
    run(&fake, &mut Stack::default(), "unmute", None);
    assert!(fake.calls().is_empty());

    let mut view = playing_view();
    view.volume = 0;
    let fake = Fake::new(view.clone());
    run(&fake, &mut Stack::default(), "unmute", None);
    assert_eq!(fake.calls()[0].1, json!({"volume": 60.0}));
    view.muted_volume = 35;
    let fake = Fake::new(view);
    run(&fake, &mut Stack::default(), "unmute", None);
    assert_eq!(fake.calls()[0].1, json!({"volume": 35.0}));
}
