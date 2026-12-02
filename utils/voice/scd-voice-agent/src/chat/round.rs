use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;

use serde_json::{Map, Value, json};
use tokio::sync::mpsc;
use voice_chat::{CallResult, ChatEvent};

use super::stream::Refused;
use super::turn::{ChatRequest, LAST_EVENT_WAIT, MAX_ACTIONS, Transcript, TurnHooks};
use crate::history::VoiceToolMark;
use crate::tools::Ran;

pub(super) enum RoundEnd {
    Done,
    Cancelled,
    Error(String),
}

pub(super) struct RoundOut {
    pub end: RoundEnd,
    pub ran: Vec<Ran>,
    pub refused: Vec<CallResult>,
}

fn too_many(name: String) -> CallResult {
    CallResult {
        name,
        args: Map::new(),
        result: json!({ "ok": false, "reason": "too_many" }),
    }
}

pub(super) async fn play_round<FBody, FSend, FutSend, FAct, FutAct, FSay, FMark>(
    hooks: &mut TurnHooks<FBody, FSend, FAct, FSay, FMark>,
    results: &[CallResult],
    words: &mut Transcript,
) -> RoundOut
where
    FBody: FnMut(&[CallResult]) -> voice_chat::ChatBody,
    FSend: FnMut(ChatRequest, mpsc::UnboundedSender<ChatEvent>) -> FutSend,
    FutSend: Future<Output = Result<(), Refused>> + Send,
    FAct: FnMut(String, Value) -> FutAct,
    FutAct: Future<Output = Option<Ran>> + Send,
    FSay: FnMut(&str),
    FMark: FnMut(&VoiceToolMark),
{
    let mut ran: Vec<Ran> = Vec::new();
    let mut refused: Vec<CallResult> = Vec::new();
    if hooks.token.is_cancelled() {
        return RoundOut {
            end: RoundEnd::Cancelled,
            ran,
            refused,
        };
    }

    let (tx, mut rx) = mpsc::unbounded_channel();
    let request = ChatRequest {
        id: hooks.id.clone(),
        speak: hooks.speak,
        body: (hooks.body)(results),
    };
    let mut send_fut = Some(Box::pin((hooks.send)(request, tx)));
    let mut pending: VecDeque<(String, Value)> = VecDeque::new();
    let mut acting: Option<Pin<Box<FutAct>>> = None;
    let mut asked: usize = 0;
    let mut end: Option<RoundEnd> = None;
    let mut wait_until: Option<Pin<Box<tokio::time::Sleep>>> = None;
    let mut open = true;

    while end.is_none() {
        if acting.is_none()
            && let Some((name, args)) = pending.pop_front()
        {
            acting = Some(Box::pin((hooks.act)(name, args)));
        }

        tokio::select! {
            biased;
            () = hooks.token.cancelled() => {
                return RoundOut { end: RoundEnd::Cancelled, ran, refused };
            }
            maybe = rx.recv(), if open => match maybe {
                Some(ChatEvent::Quiet) => {}
                Some(ChatEvent::Say { text, spoken }) => {
                    let shown = words.hear(&text, spoken.as_deref());
                    (hooks.on_say)(&shown);
                }
                Some(ChatEvent::Action { name, args }) => {
                    asked += 1;
                    if asked > MAX_ACTIONS {
                        refused.push(too_many(name));
                    } else {
                        pending.push_back((name, args));
                    }
                }
                Some(ChatEvent::Done) => end = Some(RoundEnd::Done),
                Some(ChatEvent::Cancelled) => end = Some(RoundEnd::Cancelled),
                Some(ChatEvent::Error { code }) => end = Some(RoundEnd::Error(code)),
                None => {
                    open = false;
                    if send_fut.is_none() {
                        end = Some(RoundEnd::Error("failed".into()));
                    }
                }
            },
            res = async { send_fut.as_mut().unwrap().await }, if send_fut.is_some() => {
                send_fut = None;
                match res {
                    Ok(()) if !open => end = Some(RoundEnd::Error("failed".into())),
                    Ok(()) => {
                        wait_until = Some(Box::pin(tokio::time::sleep(LAST_EVENT_WAIT)));
                    }
                    Err(err) => end = Some(RoundEnd::Error(err.code.to_owned())),
                }
            }
            () = async { wait_until.as_mut().unwrap().await }, if wait_until.is_some() => {
                wait_until = None;
                end = Some(RoundEnd::Error("failed".into()));
            }
            done = async { acting.as_mut().unwrap().await }, if acting.is_some() => {
                acting = None;
                if let Some(done) = done {
                    (hooks.on_mark)(&done.mark);
                    ran.push(done);
                }
            }
        }
    }

    let end = end.unwrap_or(RoundEnd::Error("failed".into()));
    if matches!(end, RoundEnd::Cancelled) {
        return RoundOut { end, ran, refused };
    }

    loop {
        if acting.is_none() {
            let Some((name, args)) = pending.pop_front() else {
                break;
            };
            acting = Some(Box::pin((hooks.act)(name, args)));
        }
        tokio::select! {
            biased;
            () = hooks.token.cancelled() => {
                return RoundOut { end: RoundEnd::Cancelled, ran, refused };
            }
            done = acting.as_mut().unwrap() => {
                acting = None;
                if let Some(done) = done {
                    (hooks.on_mark)(&done.mark);
                    ran.push(done);
                }
            }
        }
    }

    RoundOut { end, ran, refused }
}
