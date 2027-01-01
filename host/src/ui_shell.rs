use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{App, Builder, Slice, Store};
use sc_rpc::RpcError;
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub use crate::ui_shell_types::{
    ShellOpenArgs, ShellState, ShellToast, SoundSectionArgs, ToastCounts, ToastIdArgs, ToastTone,
};
use crate::ui_toasts::{ToastSpec, toast_from_event};

pub const UI_SHELL_KEY: &str = "ui.shell";
pub const UI_TOASTS_KEY: &str = "ui.toasts";

const MAX_TOASTS: usize = 4;
const TOAST_TTL: Duration = Duration::from_millis(4500);

#[derive(Clone)]
struct StoredToast {
    toast: ShellToast,
    dedup_key: Option<String>,
}

#[derive(Clone)]
struct ShellController {
    store: Store,
    state: Arc<Mutex<ShellState>>,
    shell_slice: Slice<ShellState>,
    toasts: Arc<Mutex<Vec<StoredToast>>>,
    pending: Arc<Mutex<Vec<ToastSpec>>>,
    drawing: Arc<AtomicBool>,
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

    fn set_drawing(&self, visible: bool) {
        self.drawing.store(visible, Ordering::Release);
        if visible {
            let queued = {
                let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
                std::mem::take(&mut *pending)
            };
            if !queued.is_empty() {
                self.push_toasts_now(queued);
            }
        }
    }

    fn push_toast(&self, spec: ToastSpec) {
        if spec.tone == ToastTone::Bad && !spec.always_show && !show_error_toasts(&self.store) {
            return;
        }
        if !self.drawing.load(Ordering::Acquire) {
            let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(ref key) = spec.dedup_key {
                pending.retain(|item| item.dedup_key.as_deref() != Some(key.as_str()));
            }
            pending.push(spec);
            while pending.len() > MAX_TOASTS {
                pending.remove(0);
            }
            return;
        }
        self.push_toasts_now(vec![spec]);
    }

    fn push_toasts_now(&self, specs: Vec<ToastSpec>) {
        let mut timers = Vec::with_capacity(specs.len());
        {
            let mut guard = self.toasts.lock().unwrap_or_else(PoisonError::into_inner);
            for spec in specs {
                let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
                let ttl = spec.ttl.unwrap_or(TOAST_TTL);
                let dedup = spec.dedup_key;
                if let Some(ref key) = dedup {
                    guard.retain(|item| item.dedup_key.as_deref() != Some(key.as_str()));
                }
                guard.push(StoredToast {
                    toast: ShellToast {
                        id,
                        tone: spec.tone,
                        key: spec.key,
                        text: spec.text,
                        badge: spec.badge,
                        counts: spec.counts,
                        action_route: spec.action_route,
                        action_key: spec.action_key,
                        action_label: spec.action_label,
                        undo_comment: spec.undo_comment,
                        undo_playlist: spec.undo_playlist,
                        import_link: spec.import_link,
                    },
                    dedup_key: dedup,
                });
                timers.push((id, ttl));
            }
            while guard.len() > MAX_TOASTS {
                guard.remove(0);
            }
            let next = guard.iter().map(|item| item.toast.clone()).collect();
            self.toasts_slice.set(next);
        }
        for (id, ttl) in timers {
            let this = self.clone();
            self.runtime.spawn(async move {
                tokio::time::sleep(ttl).await;
                this.dismiss_toast(id);
            });
        }
    }

    fn dismiss_toast(&self, id: u64) {
        let mut guard = self.toasts.lock().unwrap_or_else(PoisonError::into_inner);
        let before = guard.len();
        guard.retain(|item| item.toast.id != id);
        if guard.len() == before {
            return;
        }
        let next = guard.iter().map(|item| item.toast.clone()).collect();
        self.toasts_slice.set(next);
    }
}

fn show_error_toasts(store: &Store) -> bool {
    store
        .get(sc_settings::SLICE_KEY)
        .and_then(|slice| {
            slice
                .value
                .get("show_error_toasts")
                .and_then(Value::as_bool)
        })
        .unwrap_or(true)
}

pub fn register(app: &mut Builder) -> AbortHandle {
    let initial = ShellState::default();
    let shell_slice = app.slice(UI_SHELL_KEY, initial);
    let toasts_slice = app.slice(UI_TOASTS_KEY, Vec::<ShellToast>::new());
    let mut drawing = app.watch_drawing();
    let initial_drawing = *drawing.borrow();
    let controller = ShellController {
        store: app.store().clone(),
        state: Arc::new(Mutex::new(initial)),
        shell_slice,
        toasts: Arc::new(Mutex::new(Vec::new())),
        pending: Arc::new(Mutex::new(Vec::new())),
        drawing: Arc::new(AtomicBool::new(initial_drawing)),
        toasts_slice,
        next_id: Arc::new(AtomicU64::new(0)),
        runtime: app.runtime().clone(),
    };

    app.provide(controller.clone());
    app.method("ui.set_queue_open", set_queue_open);
    app.method("ui.toggle_queue", toggle_queue);
    app.method(
        "ui.set_lyrics_open",
        |app: App, a: ShellOpenArgs| async move { update_rpc(&app, |s| s.lyrics_open = a.open) },
    );
    app.method("ui.toggle_lyrics", |app: App, _: ()| async move {
        let opening = !app.state::<ShellController>().shell_slice.get().lyrics_open;
        if opening {
            app.state::<crate::ui_lyrics::LyricsPanelController>()
                .open_panel(&app, Some(crate::ui_lyrics::LyricsPanelTab::Lyrics), None);
            Ok(app.state::<ShellController>().shell_slice.get())
        } else {
            update_rpc(&app, |s| s.lyrics_open = false)
        }
    });
    app.method(
        "ui.set_shortcuts_open",
        |app: App, a: ShellOpenArgs| async move { update_rpc(&app, |s| s.shortcuts_open = a.open) },
    );
    app.method("ui.toggle_shortcuts", |app: App, _: ()| async move {
        update_rpc(&app, |s| s.shortcuts_open = !s.shortcuts_open)
    });
    app.method("ui.close_overlay", close_overlay);
    app.method("ui.dismiss_toast", dismiss_toast);

    let store = app.store().clone();
    let mut events = store.bus().subscribe_events();
    app.runtime()
        .spawn(async move {
            loop {
                tokio::select! {
                    biased;
                    changed = drawing.changed() => {
                        if changed.is_err() {
                            return;
                        }
                        controller.set_drawing(*drawing.borrow_and_update());
                    }
                    msg = events.recv() => match msg {
                        Ok(event) => {
                            if event.name.as_ref() == crate::hotkeys::TOGGLE_EQUALIZER_EVENT {
                                controller.update_shell(|s| {
                                    if s.sound_open && s.sound_section == crate::ui_settings::SoundSection::Eq {
                                        s.sound_open = false;
                                    } else {
                                        s.sound_open = true;
                                        s.sound_section = crate::ui_settings::SoundSection::Eq;
                                    }
                                });
                            } else if let Some(spec) = toast_from_event(&store, &event.name, &event.payload) {
                                controller.push_toast(spec);
                            }
                        }
                        Err(RecvError::Closed) => return,
                        Err(RecvError::Lagged(_)) => {}
                    },
                }
            }
        })
        .abort_handle()
}

pub(crate) fn update_rpc(
    app: &App,
    f: impl FnOnce(&mut ShellState),
) -> Result<ShellState, RpcError> {
    Ok(app.state::<ShellController>().update_shell(f))
}

async fn set_queue_open(app: App, args: ShellOpenArgs) -> Result<ShellState, RpcError> {
    if args.open {
        app.state::<crate::ui_queue::QueueController>()
            .prepare_open(&app);
    } else {
        app.state::<crate::ui_queue::QueueController>().on_close();
    }
    update_rpc(&app, |s| s.queue_open = args.open)
}

async fn toggle_queue(app: App, _: ()) -> Result<ShellState, RpcError> {
    let opening = !app.state::<ShellController>().shell_slice.get().queue_open;
    if opening {
        app.state::<crate::ui_queue::QueueController>()
            .prepare_open(&app);
    } else {
        app.state::<crate::ui_queue::QueueController>().on_close();
    }
    update_rpc(&app, |s| s.queue_open = !s.queue_open)
}

pub(crate) fn sound_open(app: &App) -> bool {
    app.state::<ShellController>().shell_slice.get().sound_open
}

async fn close_overlay(app: App, _: ()) -> Result<ShellState, RpcError> {
    if crate::ui_register::close_child_overlay(&app) {
        return Ok(app.state::<ShellController>().shell_slice.get());
    }
    let mut closed_shell = false;
    let mut closed_queue = false;
    let state = app.state::<ShellController>().update_shell(|s| {
        if s.sound_open {
            s.sound_open = false;
            closed_shell = true;
        } else if s.shortcuts_open {
            s.shortcuts_open = false;
            closed_shell = true;
        } else if s.lyrics_open {
            s.lyrics_open = false;
            closed_shell = true;
        } else if s.queue_open {
            s.queue_open = false;
            closed_shell = true;
            closed_queue = true;
        }
    });
    if closed_queue {
        app.state::<crate::ui_queue::QueueController>().on_close();
    }
    if !closed_shell {
        crate::ui_register::close_dock_if_open(&app);
    }
    Ok(state)
}

async fn dismiss_toast(app: App, args: ToastIdArgs) -> Result<(), RpcError> {
    app.state::<ShellController>().dismiss_toast(args.id);
    Ok(())
}

pub(crate) fn set_lyrics_open_state(app: &App, open: bool) {
    app.state::<ShellController>()
        .update_shell(|s| s.lyrics_open = open);
}

pub(crate) fn push_toast_spec(app: &App, spec: ToastSpec) {
    app.state::<ShellController>().push_toast(spec);
}

pub(crate) fn push_toast(app: &App, tone: ToastTone, key: &str, text: Option<String>) {
    push_toast_spec(app, ToastSpec::simple(tone, key.to_owned(), text));
}
