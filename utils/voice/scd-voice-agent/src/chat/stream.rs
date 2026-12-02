use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use sc_api::{Api, ApiError, Call};
use tokio_util::sync::CancellationToken;
use voice_chat::{ChatBody, ChatEvent, Parser, refusal};
use voice_engine::Chat;

pub const PATH: &str = "/voice/chat";
pub const EVENT_STREAM: &str = "text/event-stream";
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
pub const HOP_TIMEOUT: Duration = Duration::from_secs(8);
pub const PRO_HOP_TIMEOUT: Duration = Duration::from_secs(20);
pub const SILENCE_TIMEOUT: Duration = Duration::from_secs(40);
pub const CANCELLED_KEPT: usize = 32;

const NETWORK: &str = "network";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patience {
    pub answer: Duration,
    pub hop: Duration,
    pub pro_hop: Duration,
    pub silence: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            answer: ANSWER_TIMEOUT,
            hop: HOP_TIMEOUT,
            pro_hop: PRO_HOP_TIMEOUT,
            silence: SILENCE_TIMEOUT,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub code: &'static str,
}

impl Refused {
    pub const NETWORK: Self = Self { code: NETWORK };

    pub fn new(code: &'static str) -> Self {
        Self { code }
    }
}

#[derive(Default)]
struct Book {
    running: HashMap<String, (u64, CancellationToken)>,
    cancelled: VecDeque<String>,
}

#[derive(Default)]
pub struct CancelledRing {
    book: Mutex<Book>,
    last: AtomicU64,
}

impl CancelledRing {
    pub fn begin(&self, id: &str) -> Option<(u64, CancellationToken)> {
        let mut book = self.book();
        if book.cancelled.iter().any(|gone| gone == id) {
            return None;
        }
        let serial = self.last.fetch_add(1, Ordering::Relaxed) + 1;
        let token = CancellationToken::new();
        if let Some((_, earlier)) = book.running.insert(id.to_owned(), (serial, token.clone())) {
            earlier.cancel();
        }
        Some((serial, token))
    }

    pub fn end(&self, id: &str, serial: u64) {
        let mut book = self.book();
        if book.running.get(id).is_some_and(|(at, _)| *at == serial) {
            book.running.remove(id);
        }
    }

    pub fn cancel(&self, id: &str) {
        let mut book = self.book();
        if let Some((_, token)) = book.running.remove(id) {
            token.cancel();
        }
        if book.cancelled.iter().any(|gone| gone == id) {
            return;
        }
        if book.cancelled.len() == CANCELLED_KEPT {
            book.cancelled.pop_front();
        }
        book.cancelled.push_back(id.to_owned());
    }

    pub fn is_cancelled(&self, id: &str) -> bool {
        self.book().cancelled.iter().any(|gone| gone == id)
    }

    pub fn settle(&self, id: &str) {
        self.book().cancelled.retain(|gone| gone != id);
    }

    fn book(&self) -> MutexGuard<'_, Book> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn spoken(event: &ChatEvent) -> Option<Chat> {
    match event {
        ChatEvent::Say { text, spoken } => {
            Some(Chat::Text(spoken.as_ref().unwrap_or(text).clone()))
        }
        ChatEvent::Done => Some(Chat::Close),
        ChatEvent::Error { .. } => Some(Chat::Cut),
        ChatEvent::Action { .. } | ChatEvent::Quiet | ChatEvent::Cancelled => None,
    }
}

fn is_event_stream(headers: &[(String, String)]) -> bool {
    headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        .is_some_and(|(_, kind)| {
            kind.trim_start()
                .to_ascii_lowercase()
                .starts_with(EVENT_STREAM)
        })
}

fn map_error(error: &ApiError) -> Refused {
    match error {
        ApiError::Status { status, body, .. } => refusal(*status, body.as_bytes())
            .map(Refused::new)
            .unwrap_or(Refused::NETWORK),
        ApiError::Net { .. } | ApiError::Decode(_) => Refused::NETWORK,
    }
}

struct Tally {
    asked: Instant,
    says: usize,
    chars: usize,
    actions: usize,
    first: Option<Duration>,
    ended: Option<String>,
}

impl Tally {
    fn start() -> Self {
        Self {
            asked: Instant::now(),
            says: 0,
            chars: 0,
            actions: 0,
            first: None,
            ended: None,
        }
    }

    fn note(&mut self, event: &ChatEvent) {
        self.first.get_or_insert_with(|| self.asked.elapsed());
        match event {
            ChatEvent::Say { text, .. } => {
                self.says += 1;
                self.chars += text.chars().count();
            }
            ChatEvent::Action { .. } => self.actions += 1,
            ChatEvent::Quiet => self.ended = Some("quiet".into()),
            ChatEvent::Done => {
                self.ended.get_or_insert_with(|| "done".into());
            }
            ChatEvent::Error { code } => self.ended = Some(format!("error {code}")),
            ChatEvent::Cancelled => self.ended = Some("cancelled".into()),
        }
    }

    fn log(&self, result: &Result<(), Refused>) {
        let took_ms = self.asked.elapsed().as_millis();
        match result {
            Err(refused) => tracing::info!(code = refused.code, took_ms, "voice chat refused"),
            Ok(()) => tracing::info!(
                ended = self.ended.as_deref().unwrap_or("ended"),
                took_ms,
                first_ms = self.first.map_or(0, |first| first.as_millis()),
                says = self.says,
                chars = self.chars,
                actions = self.actions,
                "voice chat round"
            ),
        }
    }
}

pub async fn exchange(
    api: &Api,
    body: &ChatBody,
    patience: Patience,
    token: CancellationToken,
    mut on_event: impl FnMut(ChatEvent),
) -> Result<(), Refused> {
    let mut tally = Tally::start();
    let result = stream_once(api, body, patience, token, |event| {
        tally.note(&event);
        on_event(event);
    })
    .await;
    tally.log(&result);
    result
}

pub fn chat_call(body: &ChatBody, patience: Patience) -> Call {
    Call::post(PATH)
        .header("accept", EVENT_STREAM)
        .json(body)
        .timeout(patience.hop)
        .pro_timeout(patience.pro_hop)
        .stall(patience.silence)
        .quiet()
        .long_poll()
}

async fn stream_once(
    api: &Api,
    body: &ChatBody,
    patience: Patience,
    token: CancellationToken,
    mut on_event: impl FnMut(ChatEvent),
) -> Result<(), Refused> {
    if token.is_cancelled() {
        on_event(ChatEvent::Cancelled);
        return Ok(());
    }
    let call = chat_call(body, patience);
    let opened = tokio::select! {
        biased;
        () = token.cancelled() => {
            on_event(ChatEvent::Cancelled);
            return Ok(());
        }
        res = tokio::time::timeout(patience.answer, api.stream(call)) => res,
    };
    let mut streaming = match opened {
        Ok(Ok(streaming)) => streaming,
        Ok(Err(error)) => return Err(map_error(&error)),
        Err(_) => return Err(Refused::NETWORK),
    };
    if !is_event_stream(&streaming.headers) {
        return Err(Refused::NETWORK);
    }
    let mut parser = Parser::default();
    loop {
        let next = tokio::select! {
            biased;
            () = token.cancelled() => {
                on_event(ChatEvent::Cancelled);
                return Ok(());
            }
            chunk = tokio::time::timeout(patience.silence, streaming.body.next()) => chunk,
        };
        let chunk = match next {
            Ok(Some(Ok(chunk))) => chunk,
            _ => {
                on_event(ChatEvent::error(NETWORK));
                return Ok(());
            }
        };
        for frame in parser.push(&chunk) {
            if token.is_cancelled() {
                on_event(ChatEvent::Cancelled);
                return Ok(());
            }
            let Some(event) = ChatEvent::decode(&frame) else {
                continue;
            };
            let last = event.last();
            on_event(event);
            if last {
                return Ok(());
            }
        }
    }
}
