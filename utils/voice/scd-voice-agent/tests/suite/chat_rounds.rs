use crate::common;

use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use common::chat::{blank_body, ran_of};
use scd_voice_agent::chat::{
    ChatRequest, MAX_ROUNDS, Refused, TurnEnd, TurnHooks, TurnStatus, run_turn,
};
use scd_voice_agent::{Ran, VoiceToolMark};
use serde_json::{Value, json};
use tokio::sync::{Notify, mpsc};
use tokio_util::sync::CancellationToken;
use voice_chat::{CallResult, ChatEvent};

type Events = mpsc::UnboundedSender<ChatEvent>;

#[derive(Default, Clone)]
struct Seen {
    said: Arc<Mutex<Vec<String>>>,
    marked: Arc<Mutex<Vec<String>>>,
    acted: Arc<Mutex<Vec<String>>>,
    asked: Arc<AtomicUsize>,
    results: Arc<Mutex<Vec<Vec<CallResult>>>>,
}

impl Seen {
    fn said(&self) -> Vec<String> {
        self.said.lock().unwrap().clone()
    }

    fn marked(&self) -> Vec<String> {
        self.marked.lock().unwrap().clone()
    }

    fn acted(&self) -> Vec<String> {
        self.acted.lock().unwrap().clone()
    }

    fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

async fn run<FS, FutS, FA, FutA>(
    seen: &Seen,
    token: CancellationToken,
    mut send: FS,
    mut act: FA,
) -> TurnEnd
where
    FS: FnMut(usize, Events) -> FutS,
    FutS: Future<Output = Result<(), Refused>> + Send,
    FA: FnMut(String) -> FutA,
    FutA: Future<Output = Option<Ran>> + Send,
{
    let (said, marked, results, asked) = (
        seen.said.clone(),
        seen.marked.clone(),
        seen.results.clone(),
        seen.asked.clone(),
    );
    let acted = seen.acted.clone();
    run_turn(TurnHooks {
        id: "t".into(),
        speak: false,
        rounds: MAX_ROUNDS,
        token,
        body: blank_body,
        send: move |request: ChatRequest, tx: Events| {
            results.lock().unwrap().push(request.body.results.clone());
            send(asked.fetch_add(1, Ordering::SeqCst), tx)
        },
        act: move |name: String, _: Value| {
            acted.lock().unwrap().push(name.clone());
            act(name)
        },
        on_say: move |delta: &str| said.lock().unwrap().push(delta.to_owned()),
        on_mark: move |mark: &VoiceToolMark| marked.lock().unwrap().push(mark.tool.clone()),
    })
    .await
}

fn action(name: &str) -> ChatEvent {
    ChatEvent::Action {
        name: name.into(),
        args: Default::default(),
    }
}

fn say(text: &str) -> ChatEvent {
    ChatEvent::Say {
        text: text.into(),
        spoken: None,
    }
}

async fn plain(name: String) -> Option<Ran> {
    Some(ran_of(&name, false))
}

async fn returning(name: String) -> Option<Ran> {
    Some(ran_of(&name, true))
}

fn once(
    events: Vec<ChatEvent>,
) -> impl FnMut(usize, Events) -> std::future::Ready<Result<(), Refused>> {
    move |_, tx| {
        for event in events.clone() {
            let _ = tx.send(event);
        }
        std::future::ready(Ok(()))
    }
}

#[tokio::test(start_paused = true)]
async fn actions_run_in_order_and_say_deltas_accumulate() {
    let seen = Seen::default();
    let script = vec![
        action("pause"),
        say("Раз"),
        action("next"),
        say(" два"),
        ChatEvent::Done,
    ];
    let end = run(&seen, CancellationToken::new(), once(script), plain).await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert_eq!(end.say, "Раз два");
    assert_eq!(seen.said(), ["Раз", " два"]);
    assert_eq!(seen.acted(), ["pause", "next"]);
    assert_eq!(seen.marked(), ["pause", "next"]);
    assert_eq!(seen.asked(), 1);
}

#[tokio::test(start_paused = true)]
async fn an_action_the_app_did_not_run_leaves_no_result_no_mark_and_no_round() {
    let seen = Seen::default();
    let script = vec![action("ghost"), ChatEvent::Done];
    let end = run(&seen, CancellationToken::new(), once(script), |_| async {
        None
    })
    .await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert!(end.marks.is_empty());
    assert_eq!(seen.asked(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_quiet_answer_ends_well_with_nothing_said_and_nothing_done() {
    let seen = Seen::default();
    let script = vec![ChatEvent::Quiet, ChatEvent::Done];
    let end = run(&seen, CancellationToken::new(), once(script), plain).await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert!(end.say.is_empty());
    assert!(end.marks.is_empty());
    assert!(seen.acted().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_event_ends_the_turn_quietly_and_keeps_what_was_done() {
    let seen = Seen::default();
    let acted = Arc::new(Notify::new());
    let gate = acted.clone();
    let send = move |_, tx: Events| {
        let gate = gate.clone();
        async move {
            let _ = tx.send(action("pause"));
            gate.notified().await;
            let _ = tx.send(say("Ну"));
            let _ = tx.send(ChatEvent::Cancelled);
            Ok(())
        }
    };
    let act = move |name: String| {
        let done = acted.clone();
        async move {
            let ran = ran_of(&name, false);
            done.notify_one();
            Some(ran)
        }
    };
    let end = run(&seen, CancellationToken::new(), send, act).await;
    assert_eq!(end.status, TurnStatus::Cancelled);
    assert_eq!(end.say, "Ну");
    assert_eq!(seen.marked(), ["pause"]);
    assert_eq!(end.marks.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn actions_queued_behind_a_cancel_do_not_run() {
    let seen = Seen::default();
    let script = vec![action("slow"), action("queued"), ChatEvent::Cancelled];
    let end = run(&seen, CancellationToken::new(), once(script), |_| async {
        std::future::pending::<Option<Ran>>().await
    })
    .await;
    assert_eq!(end.status, TurnStatus::Cancelled);
    assert!(!seen.acted().contains(&"queued".to_owned()));
    assert!(end.marks.is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_cancel_that_lands_while_a_returning_tool_runs_starts_no_other_round() {
    let seen = Seen::default();
    let token = CancellationToken::new();
    let cancel = token.clone();
    let script = vec![action("search"), ChatEvent::Done];
    let end = run(&seen, token, once(script), move |name| {
        cancel.cancel();
        returning(name)
    })
    .await;
    assert_eq!(end.status, TurnStatus::Cancelled);
    assert_eq!(seen.asked(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_turn_cancelled_before_it_starts_sends_nothing() {
    let seen = Seen::default();
    let token = CancellationToken::new();
    token.cancel();
    let end = run(&seen, token, once(vec![ChatEvent::Done]), plain).await;
    assert_eq!(end.status, TurnStatus::Cancelled);
    assert_eq!(seen.asked(), 0);
    assert!(end.say.is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_rejected_call_fails_with_its_code_and_runs_nothing() {
    let seen = Seen::default();
    let send = |_, _tx: Events| std::future::ready(Err(Refused::new("rate_limited")));
    let end = run(&seen, CancellationToken::new(), send, plain).await;
    assert_eq!(end.status, TurnStatus::Failed("rate_limited".into()));
    assert!(seen.acted().is_empty());
    assert!(end.say.is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_error_event_after_the_stream_started_fails_the_turn_and_keeps_what_was_said() {
    let seen = Seen::default();
    let script = vec![say("Нача"), ChatEvent::error("network")];
    let end = run(&seen, CancellationToken::new(), once(script), plain).await;
    assert_eq!(end.status, TurnStatus::Failed("network".into()));
    assert_eq!(end.say, "Нача");
}

#[tokio::test(start_paused = true)]
async fn events_after_the_final_one_are_ignored() {
    let seen = Seen::default();
    let script = vec![say("Всё."), ChatEvent::Done, say(" лишнее"), action("next")];
    let end = run(&seen, CancellationToken::new(), once(script), plain).await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert_eq!(end.say, "Всё.");
    assert!(seen.acted().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_failed_tool_result_goes_back_to_the_model_in_the_next_round() {
    let seen = Seen::default();
    let send = |round: usize, tx: Events| {
        let events = if round == 0 {
            vec![action("seek"), ChatEvent::Done]
        } else {
            vec![say("Не вышло."), ChatEvent::Done]
        };
        for event in events {
            let _ = tx.send(event);
        }
        std::future::ready(Ok(()))
    };
    let act = |name: String| async move {
        let mut ran = ran_of(&name, false);
        ran.result = json!({ "ok": false, "reason": "failed" });
        ran.returns = true;
        ran.mark.ok = false;
        Some(ran)
    };
    let end = run(&seen, CancellationToken::new(), send, act).await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert_eq!(seen.asked(), 2);
    let results = seen.results.lock().unwrap();
    assert!(results[0].is_empty());
    assert_eq!(results[1].len(), 1);
    assert_eq!(results[1][0].result["reason"], "failed");
}

#[tokio::test(start_paused = true)]
async fn a_new_round_joins_its_words_to_the_earlier_ones_with_a_space() {
    let seen = Seen::default();
    let send = |round: usize, tx: Events| {
        let events = if round == 0 {
            vec![say("Ищу"), action("search"), ChatEvent::Done]
        } else {
            vec![say("Нашла"), ChatEvent::Done]
        };
        for event in events {
            let _ = tx.send(event);
        }
        std::future::ready(Ok(()))
    };
    let end = run(&seen, CancellationToken::new(), send, returning).await;
    assert_eq!(end.say, "Ищу Нашла");
    assert_eq!(seen.said(), ["Ищу", " Нашла"]);
}
