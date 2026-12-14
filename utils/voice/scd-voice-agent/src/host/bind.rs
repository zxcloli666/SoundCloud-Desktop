use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use sc_api::Api;
use sc_app::App;
use voice_engine::{Command, Engine, Outcome};

use super::pump;
use super::slices::Slices;
use super::{Running, Voice};
use crate::chat::{ChatSession, Patience, SessionDeps};
use crate::exec::{AppBridge, CatalogLink, Deps, Executor, Port, Sink};
use crate::library::{self, AppSource, Source};
use crate::live::VoicePhase;
use crate::shown::Shown;

pub const OWNED_SETTLE: Duration = Duration::from_secs(5);

struct EngineSink {
    engine: Engine,
    slices: Slices,
}

impl Sink for EngineSink {
    fn done(&self, id: &str, outcome: Outcome) {
        self.engine.send(Command::Done {
            id: id.to_owned(),
            outcome,
        });
    }

    fn reread(&self, id: &str) -> bool {
        let thinking = self.slices.state.get().phase == VoicePhase::Thinking;
        if thinking {
            self.engine.send(Command::Reread(id.to_owned()));
        }
        thinking
    }
}

fn running(app: &App) -> Option<Arc<Running>> {
    app.state::<Voice>().0.clone()
}

pub fn bind(app: &App) {
    let Some(running) = running(app) else {
        return;
    };
    let voice = running.link.voice.clone();
    let catalog = CatalogLink {
        catalog: running.link.catalog.clone(),
        engine: Some(running.link.engine.clone()),
        liked: Arc::new(move || voice.config().boosts.artists),
    };
    let port = Arc::new(AppBridge::from_app(
        app.clone(),
        Some(catalog),
        Some(running.link.slices.open_news.clone()),
    ));
    let api: Api = running.link.catalog.api.clone();
    let source = Arc::new(AppSource {
        app: app.clone(),
        api,
    });
    bind_with(app, port, source, OWNED_SETTLE);
}

pub fn bind_with(app: &App, port: Arc<dyn Port>, source: Arc<dyn Source>, settle: Duration) {
    let Some(running) = running(app) else {
        return;
    };
    let link = &running.link;
    let chat = Arc::new(
        ChatSession::new(SessionDeps {
            api: link.catalog.api.clone(),
            voice: link.voice.clone(),
            port: port.clone(),
            sink: Arc::new(link.engine.clone()),
            island: link.island.clone(),
            reply: Shown::clone(&link.slices.reply),
            chat: Shown::clone(&link.slices.chat),
            star: link.star.clone(),
            patience: Patience::default(),
            rt: app.runtime().clone(),
        })
        .with_direct(link.direct.clone()),
    );
    *link
        .chat
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(chat.clone());
    let sink = Arc::new(EngineSink {
        engine: link.engine.clone(),
        slices: link.slices.clone(),
    });
    let executor = Executor::start(Deps {
        port,
        voice: link.voice.clone(),
        island: link.island.clone(),
        undo: Shown::clone(&link.slices.undo),
        sink,
        source: pump::source,
        chat: Some(chat),
    });
    *link
        .exec
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(executor);
    let mut drawing = app.watch_drawing();
    let initial_drawing = *drawing.borrow();
    link.drawing.store(initial_drawing, Ordering::Relaxed);
    if !initial_drawing && link.meter.load(Ordering::Relaxed) {
        link.send(Command::Meter(false));
    }
    let watch_link = link.clone();
    let watch_task = app.runtime().spawn(async move {
        while drawing.changed().await.is_ok() {
            let visible = *drawing.borrow_and_update();
            watch_link.drawing.store(visible, Ordering::Relaxed);
            if watch_link.meter.load(Ordering::Relaxed) {
                watch_link.send(Command::Meter(visible));
            }
        }
    });
    if let Some(old) = link
        .drawing_task
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .replace(watch_task.abort_handle())
    {
        old.abort();
    }
    library::follow(
        app.clone(),
        link.voice.clone(),
        link.library.clone(),
        source,
        settle,
    );
    let hw_link = link.clone();
    app.runtime().spawn(async move {
        let _ = tokio::task::spawn_blocking(crate::hw::detect_hardware).await;
        hw_link.publish_llm_status();
    });
}
