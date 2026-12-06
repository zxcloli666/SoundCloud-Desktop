use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_settings::SoundSection;
use crate::ui_toasts::toast_from_event;

pub const UI_SHELL_KEY: &str = "ui.shell";
pub const UI_TOASTS_KEY: &str = "ui.toasts";

const MAX_TOASTS: usize = 4;
const TOAST_TTL: Duration = Duration::from_millis(4500);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShellState {
    pub queue_open: bool,
    pub lyrics_open: bool,
    pub shortcuts_open: bool,
    pub sound_open: bool,
    pub sound_section: SoundSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ShellOpenArgs {
    pub open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SoundSectionArgs {
    pub section: SoundSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ToastTone {
    Info,
    Ok,
    Warn,
    Bad,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShellToast {
    #[ts(type = "number")]
    pub id: u64,
    pub tone: ToastTone,
    pub key: String,
    pub text: Option<String>,
    pub action_route: Option<String>,
    pub action_key: Option<String>,
    pub action_label: Option<String>,
    pub undo_comment: Option<String>,
    pub import_link: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ToastIdArgs {
    #[ts(type = "number")]
    pub id: u64,
}

#[derive(Clone)]
struct ShellController {
    state: Arc<Mutex<ShellState>>,
    shell_slice: Slice<ShellState>,
    toasts: Arc<Mutex<Vec<ShellToast>>>,
    toasts_slice: Slice<Vec<ShellToast>>,
    next_id: Arc<AtomicU64>,
    runtime: Handle,
}

impl ShellController {
    fn update_shell(&self, f: impl FnOnce(&mut ShellState)) -> ShellState {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut guard);
        let next = *guard;
        drop(guard);
        self.shell_slice.set_if_changed(next);
        next
    }

    fn push_toast(&self, spec: crate::ui_toasts::ToastSpec) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let ttl = spec.ttl.unwrap_or(TOAST_TTL);
        let toast = ShellToast {
            id,
            tone: spec.tone,
            key: spec.key,
            text: spec.text,
            action_route: spec.action_route,
            action_key: spec.action_key,
            action_label: spec.action_label,
            undo_comment: spec.undo_comment,
            import_link: spec.import_link,
        };
        let next = {
            let mut guard = self.toasts.lock().unwrap_or_else(PoisonError::into_inner);
            guard.push(toast);
            while guard.len() > MAX_TOASTS {
                guard.remove(0);
            }
            guard.clone()
        };
        self.toasts_slice.set(next);
        let this = self.clone();
        self.runtime.spawn(async move {
            tokio::time::sleep(ttl).await;
            this.dismiss_toast(id);
        });
    }

    fn dismiss_toast(&self, id: u64) {
        let next = {
            let mut guard = self.toasts.lock().unwrap_or_else(PoisonError::into_inner);
            let before = guard.len();
            guard.retain(|item| item.id != id);
            if guard.len() == before {
                return;
            }
            guard.clone()
        };
        self.toasts_slice.set(next);
    }
}

pub fn register(app: &mut Builder) -> AbortHandle {
    let initial = ShellState::default();
    let shell_slice = app.slice(UI_SHELL_KEY, initial);
    let toasts_slice = app.slice(UI_TOASTS_KEY, Vec::<ShellToast>::new());
    let controller = ShellController {
        state: Arc::new(Mutex::new(initial)),
        shell_slice,
        toasts: Arc::new(Mutex::new(Vec::new())),
        toasts_slice,
        next_id: Arc::new(AtomicU64::new(0)),
        runtime: app.runtime().clone(),
    };

    app.provide(controller.clone());
    app.method("ui.set_queue_open", set_queue_open);
    app.method("ui.toggle_queue", toggle_queue);
    app.method("ui.set_lyrics_open", set_lyrics_open);
    app.method("ui.toggle_lyrics", toggle_lyrics);
    app.method("ui.set_shortcuts_open", set_shortcuts_open);
    app.method("ui.toggle_shortcuts", toggle_shortcuts);
    app.method("ui.set_sound_open", set_sound_open);
    app.method("ui.toggle_sound", toggle_sound);
    app.method("ui.open_sound_section", open_sound_section);
    app.method("ui.close_overlay", close_overlay);
    app.method("ui.dismiss_toast", dismiss_toast);

    let store = app.store().clone();
    let mut drawing = app.watch_drawing();
    app.runtime()
        .spawn(async move {
            let mut events = (*drawing.borrow()).then(|| store.bus().subscribe_events());
            loop {
                if let Some(rx) = events.as_mut() {
                    tokio::select! {
                        biased;
                        changed = drawing.changed() => {
                            if changed.is_err() {
                                return;
                            }
                            if !*drawing.borrow_and_update() {
                                events = None;
                            }
                        }
                        msg = rx.recv() => match msg {
                            Ok(event) => {
                                if let Some(spec) = toast_from_event(&store, &event.name, &event.payload) {
                                    controller.push_toast(spec);
                                }
                            }
                            Err(RecvError::Closed) => return,
                            Err(RecvError::Lagged(_)) => {}
                        },
                    }
                } else {
                    if drawing.changed().await.is_err() {
                        return;
                    }
                    if *drawing.borrow_and_update() {
                        events = Some(store.bus().subscribe_events());
                    }
                }
            }
        })
        .abort_handle()
}

async fn set_queue_open(app: App, args: ShellOpenArgs) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.queue_open = args.open;
    }))
}

async fn toggle_queue(app: App, _: ()) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.queue_open = !s.queue_open;
    }))
}

async fn set_lyrics_open(app: App, args: ShellOpenArgs) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.lyrics_open = args.open;
    }))
}

async fn toggle_lyrics(app: App, _: ()) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.lyrics_open = !s.lyrics_open;
    }))
}

async fn set_shortcuts_open(app: App, args: ShellOpenArgs) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.shortcuts_open = args.open;
    }))
}

async fn toggle_shortcuts(app: App, _: ()) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.shortcuts_open = !s.shortcuts_open;
    }))
}

async fn set_sound_open(app: App, args: ShellOpenArgs) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.sound_open = args.open;
    }))
}

async fn toggle_sound(app: App, _: ()) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.sound_open = !s.sound_open;
    }))
}

async fn open_sound_section(app: App, args: SoundSectionArgs) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(|s| {
        s.sound_open = true;
        s.sound_section = args.section;
    }))
}

async fn close_overlay(app: App, _: ()) -> Result<ShellState, RpcError> {
    let closed_child = app
        .state::<crate::ui_voice::VoiceUiController>()
        .close_island_if_open(&app)
        || app
            .state::<crate::ui_together::TogetherUiController>()
            .close_overlay_if_open(&app)
        || app
            .state::<crate::ui_import::ImportUiController>()
            .close_overlay_if_open(&app);
    if closed_child {
        return Ok(app.state::<ShellController>().shell_slice.get());
    }
    Ok(app.state::<ShellController>().update_shell(|s| {
        if s.sound_open {
            s.sound_open = false;
        } else if s.shortcuts_open {
            s.shortcuts_open = false;
        } else if s.lyrics_open {
            s.lyrics_open = false;
        } else if s.queue_open {
            s.queue_open = false;
        }
    }))
}

pub(crate) fn push_toast_spec(app: &App, spec: crate::ui_toasts::ToastSpec) {
    app.state::<ShellController>().push_toast(spec);
}

pub(crate) fn push_toast(app: &App, tone: ToastTone, key: &str, text: Option<String>) {
    push_toast_spec(
        app,
        crate::ui_toasts::ToastSpec::simple(tone, key.to_owned(), text),
    );
}

async fn dismiss_toast(app: App, args: ToastIdArgs) -> Result<(), RpcError> {
    app.state::<ShellController>().dismiss_toast(args.id);
    Ok(())
}
