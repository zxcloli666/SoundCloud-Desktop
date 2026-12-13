use crate::common;

use common::chat::command as cmd;
use scd_voice_agent::chat::{
    ActiveTurn, Brief, ContextInput, DIALOG_TTL_MS, DIALOG_TURNS, Exchange, Failure, UNANSWERED_MS,
    Unanswered, build_context, candidates_of, dialog_messages, failure_of, live_dialog,
    with_exchange,
};
use scd_voice_agent::{Repeat, RoomView, SleepView};
use voice_chat::{ChatMessage, ChatRole};
use voice_engine::EntityEvent;

#[test]
fn unanswered_dialog_context_and_failure_codes_match_rules() {
    assert_eq!(UNANSWERED_MS, 20_000);
    let mut turns = Unanswered::new(UNANSWERED_MS);
    let first = ActiveTurn {
        id: "a".into(),
        heard: "психосис гот раша включи мне".into(),
        answered: false,
    };
    turns.leave(&first, 1_000);
    assert_eq!(
        turns.text("b", "ну включи", 4_000, None),
        "психосис гот раша включи мне\nну включи"
    );
    assert_eq!(
        turns.text("b", "ну включи", 4_000, Some(&first)),
        "психосис гот раша включи мне\nну включи"
    );
    assert_eq!(turns.text("b", "дальше", 30_000, None), "дальше");
    assert_eq!(
        turns.text("a", &first.heard, 2_000, Some(&first)),
        first.heard
    );
    turns.clear();
    assert_eq!(turns.text("c", "дальше", 2_000, None), "дальше");

    let mut dialog = Vec::new();
    let now = 10_000_000;
    for n in 0..(DIALOG_TURNS + 4) {
        dialog = with_exchange(
            &dialog,
            Exchange {
                at: now + n as i64,
                user: format!("вопрос {n}"),
                assistant: format!("ответ {n}"),
            },
        );
    }
    assert_eq!(dialog.len(), DIALOG_TURNS);
    assert_eq!(dialog[0].user, "вопрос 4");
    let last = dialog.last().unwrap().at;
    assert_eq!(
        live_dialog(&dialog, last + DIALOG_TTL_MS).len(),
        DIALOG_TURNS
    );
    assert!(live_dialog(&dialog, last + DIALOG_TTL_MS + 1).is_empty());
    let messages = dialog_messages(&dialog, last + 1_000);
    assert_eq!(messages.len(), DIALOG_TURNS * 2);
    assert_eq!(
        messages[messages.len() - 2..],
        [
            ChatMessage {
                role: ChatRole::User,
                text: "вопрос 13".into(),
            },
            ChatMessage {
                role: ChatRole::Assistant,
                text: "ответ 13".into(),
            },
        ]
    );
    let empty_ignored = with_exchange(
        &dialog,
        Exchange {
            at: last + 5,
            user: "пауза".into(),
            assistant: "   ".into(),
        },
    );
    assert_eq!(empty_ignored.len(), DIALOG_TURNS);

    let mut command = cmd("none", "привет", false);
    command.candidates = (1..=7)
        .map(|n| EntityEvent {
            kind: "track",
            name: format!("Track {n}"),
            artist: "Artist".into(),
            popularity: 9,
            id: format!("t{n}"),
        })
        .collect();
    let offered = candidates_of(&command);
    assert_eq!(offered.len(), 5);
    let context = build_context(ContextInput {
        track: Some(Brief {
            title: "Положение".into(),
            artist: "Скриптонит".into(),
        }),
        liked: true,
        disliked: false,
        superliked: true,
        position: 61.4,
        duration: 200.2,
        playing: true,
        volume: 80,
        shuffle: false,
        repeat: Repeat::All,
        next: (0..9)
            .map(|i| Brief {
                title: format!("T{i}"),
                artist: "A".into(),
            })
            .collect(),
        candidates: offered,
        page: String::new(),
        time: "2026-11-11 08:05".into(),
        weekday: "Wednesday",
        app_language: "ru".into(),
        sleep: Some(SleepView::EndsAt(100_000 + 180_000)),
        effect: Some("slowed_reverb".into()),
        room: Some(RoomView {
            host: true,
            code: "K7M2QP".into(),
            listeners: 2,
            open: true,
        }),
        now_ms: 100_000,
        talking: true,
    });
    assert_eq!(context["queue_next"].as_array().unwrap().len(), 5);
    assert_eq!(context["candidates"].as_array().unwrap().len(), 5);
    assert_eq!(context["page"], "");
    assert_eq!(context["talk_mode"], true);
    assert_eq!(context["now_playing"]["position"], 61);
    assert_eq!(context["now_playing"]["duration"], 200);
    assert_eq!(context["now_playing"]["superliked"], true);
    assert!(context["now_playing"].get("disliked").is_none());
    assert_eq!(context["sleep_timer"]["minutes_left"], 3);
    assert_eq!(context["effect"], "slowed_reverb");
    assert_eq!(context["together"]["role"], "host");
    assert_eq!(context["together"]["code"], "K7M2QP");
    assert_eq!(context["together"]["listeners"], 2);
    assert_eq!(context["together"]["open"], true);

    assert_eq!(failure_of("rate_limited"), Failure::Busy);
    assert_eq!(failure_of("unavailable"), Failure::Down);
    assert_eq!(failure_of("star_required"), Failure::NoStar);
    assert_eq!(failure_of("network"), Failure::Lost);
    assert_eq!(failure_of("deadline"), Failure::Lost);
}
