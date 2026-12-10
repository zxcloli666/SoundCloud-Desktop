use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use scd_voice_agent::chat::{ChatSession, ChatStep, Patience, SessionDeps};
use scd_voice_agent::{Island, Shown, Stack, VoiceChat, VoiceIsland, VoiceReply};
use voice_engine::CommandEvent;

use super::chat::{SinkLog, api_for, command};
use super::port::{Fake, fake};
use super::sse::{FakeChat, Step};
use super::{Started, start_with};

pub struct Fixture {
    pub started: Started,
    pub session: Arc<ChatSession>,
    pub sink: Arc<SinkLog>,
    pub server: FakeChat,
    pub port: Arc<Fake>,
    pub star: Arc<AtomicBool>,
    _dir: tempfile::TempDir,
}

pub async fn fixture(rounds: Vec<Vec<Step>>) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let server = FakeChat::start(rounds).await;
    let slots = Arc::new(Mutex::new(None));
    let grab = slots.clone();
    let started = start_with(dir.path(), sc_settings::Language::Ru, move |builder| {
        let island = builder.slice("t.island", VoiceIsland::default());
        let reply = builder.slice("t.reply", VoiceReply::default());
        let chat = builder.slice("t.chat", VoiceChat::default());
        *grab.lock().unwrap() = Some((island, reply, chat));
        None
    });
    let (island_s, reply_s, chat_s) = slots.lock().unwrap().take().unwrap();
    let time = started.time.clone();
    let island = Island::new(
        island_s,
        tokio::runtime::Handle::current(),
        Arc::new(move || time.load(Ordering::SeqCst)),
        Arc::new(|| {}),
    );
    let sink = Arc::new(SinkLog::default());
    let port = fake();
    let star = Arc::new(AtomicBool::new(true));
    let session = Arc::new(ChatSession::new(SessionDeps {
        api: api_for(dir.path(), &server.base),
        voice: started.voice.clone(),
        port: port.clone(),
        sink: sink.clone(),
        island,
        reply: Shown::new(reply_s),
        chat: Shown::new(chat_s),
        star: star.clone(),
        patience: Patience::default(),
        rt: tokio::runtime::Handle::current(),
    }));
    Fixture {
        started,
        session,
        sink,
        server,
        port,
        star,
        _dir: dir,
    }
}

impl Fixture {
    pub async fn turn(&self, cmd: CommandEvent) -> ChatStep {
        let session = self.session.clone();
        tokio::time::timeout(Duration::from_secs(60), async move {
            let mut stack = Stack::default();
            session.run_step_async(&cmd, &mut stack).await
        })
        .await
        .expect("the turn never ended")
    }

    pub async fn say(&self, id: &str, heard: &str) -> ChatStep {
        let mut cmd = command("none", heard, false);
        cmd.id = id.into();
        self.turn(cmd).await
    }

    pub fn advance(&self, ms: i64) {
        self.started.time.fetch_add(ms, Ordering::SeqCst);
    }
}
