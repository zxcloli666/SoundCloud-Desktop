mod build;
mod read;
mod types;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{App, Builder, Slice, Store};
use sc_library::{ClusterId, LibraryStation};
use sc_player::{NOW_KEY, Player, QUEUE_KEY};
use sc_rpc::RpcError;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};
use crate::ui_shell::{ShellState, ToastTone, UI_SHELL_KEY, push_toast, push_toast_spec};
use crate::ui_toasts::ToastSpec;

pub use self::types::{
    QueueGroup, QueueHeadView, QueueListItem, QueueListView, QueuePlayedArgs, QueueRowTone,
    UI_QUEUE_HEAD_KEY, UI_QUEUE_LIST_KEY,
};

const UNDO_TTL: Duration = Duration::from_millis(5000);

#[derive(Clone)]
pub struct QueueSlices {
    pub(crate) head: Slice<QueueHeadView>,
    pub(crate) list: Slice<QueueListView>,
}

#[derive(Clone)]
pub(crate) struct QueueController {
    inner: Arc<Mutex<QueueUiState>>,
}

#[derive(Default)]
struct QueueUiState {
    played_open: bool,
    starting_wave: bool,
    last_head: QueueHeadView,
    last_list: QueueListView,
    slices: Option<QueueSlices>,
}

impl QueueController {
    fn new(head: QueueHeadView, list: QueueListView) -> Self {
        Self {
            inner: Arc::new(Mutex::new(QueueUiState {
                played_open: false,
                starting_wave: false,
                last_head: head,
                last_list: list,
                slices: None,
            })),
        }
    }

    fn attach(&self, slices: QueueSlices) {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slices = Some(slices);
    }

    pub(crate) fn prepare_open(&self, app: &App) {
        if !app.drawing() {
            return;
        }
        self.sync(app.store(), app.state::<Player>(), true);
    }

    pub(crate) fn on_close(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.played_open = false;
    }

    fn try_begin_wave(&self, store: &Store, player: &Player) -> bool {
        {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            if guard.starting_wave {
                return false;
            }
            guard.starting_wave = true;
        }
        self.sync(store, player, false);
        true
    }

    fn finish_wave(&self, store: &Store, player: &Player) {
        {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            if !guard.starting_wave {
                return;
            }
            guard.starting_wave = false;
        }
        self.sync(store, player, false);
    }

    fn sync(&self, store: &Store, player: &Player, force_list: bool) {
        let open = is_queue_open(store);
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if !open && !force_list && guard.played_open {
            guard.played_open = false;
        }
        let head = build::build_head(store, player, guard.starting_wave);
        let head_next = (head != guard.last_head).then(|| {
            guard.last_head = head.clone();
            head
        });
        let list_next = if open || force_list {
            let built = build::build_list(store, player, guard.played_open);
            (built != guard.last_list).then(|| {
                guard.last_list = built.clone();
                built
            })
        } else {
            None
        };
        let Some(slices) = guard.slices.clone() else {
            return;
        };
        if let Some(head) = head_next {
            slices.head.set(head);
        }
        if let Some(list) = list_next {
            slices.list.set(list);
        }
    }

    fn set_played_open(&self, store: &Store, player: &Player, open: bool) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.played_open == open {
            return open;
        }
        guard.played_open = open;
        drop(guard);
        self.sync(store, player, true);
        open
    }

    fn toggle_played(&self, store: &Store, player: &Player) -> bool {
        let next = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.played_open = !guard.played_open;
            guard.played_open
        };
        self.sync(store, player, true);
        next
    }
}

pub(crate) fn register(app: &mut Builder) -> QueueSlices {
    let head_view = QueueHeadView {
        empty: true,
        autoplay: read::read_autoplay(app.store()),
        ..QueueHeadView::default()
    };
    let list_view = QueueListView::default();
    let slices = QueueSlices {
        head: app.slice(UI_QUEUE_HEAD_KEY, head_view.clone()),
        list: app.slice(UI_QUEUE_LIST_KEY, list_view.clone()),
    };
    app.provide(QueueController::new(head_view, list_view));
    app.method("ui.queue_toggle_played", toggle_played);
    app.method("ui.queue_set_played_open", set_played_open);
    app.method("ui.queue_clear", clear_queue);
    app.method("ui.queue_play_wave", play_wave);
    slices
}

pub(crate) fn bind(app: &App, slices: QueueSlices) -> AbortHandle {
    let store = app.store().clone();
    let player = app.state::<Player>().clone();
    let controller = app.state::<QueueController>().clone();
    controller.attach(slices);
    let drawing = app.watch_drawing();

    app.runtime()
        .spawn(async move {
            run_projection(store.clone(), drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys.iter().any(|k| is_relevant(k)),
                };
                if hit {
                    controller.sync(&store, &player, false);
                }
            })
            .await;
        })
        .abort_handle()
}

fn is_relevant(key: &str) -> bool {
    matches!(
        key,
        QUEUE_KEY | NOW_KEY | sc_settings::SLICE_KEY | UI_SHELL_KEY
    ) || key.starts_with("playlist:")
        || key.starts_with("track:")
        || key.starts_with("user:")
        || key.starts_with("local_track:")
}

fn is_queue_open(store: &Store) -> bool {
    store
        .get(UI_SHELL_KEY)
        .and_then(|s| serde_json::from_value::<ShellState>((*s.value).clone()).ok())
        .is_some_and(|st| st.queue_open)
}

async fn toggle_played(app: App, _: ()) -> Result<bool, RpcError> {
    Ok(app
        .state::<QueueController>()
        .toggle_played(app.store(), app.state::<Player>()))
}

async fn set_played_open(app: App, args: QueuePlayedArgs) -> Result<bool, RpcError> {
    Ok(app.state::<QueueController>().set_played_open(
        app.store(),
        app.state::<Player>(),
        args.open,
    ))
}

async fn clear_queue(app: App, _: ()) -> Result<usize, RpcError> {
    let count = app.state::<Player>().clear();
    if count > 0 {
        let mut spec = ToastSpec::simple(
            ToastTone::Info,
            "queue.cleared".to_owned(),
            Some(count.to_string()),
        );
        spec.action_key = Some("undo_queue_clear".to_owned());
        spec.ttl = Some(UNDO_TTL);
        push_toast_spec(&app, spec);
    }
    Ok(count)
}

struct WaveGuard {
    controller: QueueController,
    app: App,
}

impl Drop for WaveGuard {
    fn drop(&mut self) {
        self.controller
            .finish_wave(self.app.store(), self.app.state::<Player>());
    }
}

async fn play_wave(app: App, _: ()) -> Result<(), RpcError> {
    let controller = app.state::<QueueController>().clone();
    if !controller.try_begin_wave(app.store(), app.state::<Player>()) {
        return Ok(());
    }
    let _guard = WaveGuard {
        controller,
        app: app.clone(),
    };
    let ok = app
        .dispatch_args(
            "library.play_station",
            LibraryStation {
                station: ClusterId::Wave,
            },
        )
        .await
        .is_ok_and(|v| v.as_bool() != Some(false));
    if !ok {
        push_toast(&app, ToastTone::Bad, "queue.wave_failed", None);
    }
    Ok(())
}
