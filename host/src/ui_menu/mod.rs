mod actions_playlist;
mod actions_track;
mod album_menu;
mod artist_menu;
mod build_playlist;
mod build_track;
pub(crate) mod track_meta;
mod types;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use sc_cache::Cache;
use sc_library::{BLOCKED_KEY, Library};
use sc_player::QUEUE_KEY;
use sc_rpc::RpcError;
use serde_json::Value;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};
use crate::ui_selection::{SelectionController, UI_SELECTION_KEY};
use crate::ui_shell::{ToastTone, push_toast};
use crate::ui_voice::UI_ROUTE_KEY;

pub use self::types::{
    ArtistMenuKind, ContextMenuGroup, ContextMenuHeader, ContextMenuItem, ContextMenuView,
    MenuCopyDoneArgs, MenuCopyKind, MenuIcon, MenuRunOutcome, OpenAlbumMenuArgs,
    OpenArtistMenuArgs, OpenPlaylistMenuArgs, OpenTrackMenuArgs, RunMenuArgs, TrackMenuSurface,
    UI_CONTEXT_MENU_KEY,
};

#[derive(Clone)]
enum OpenTarget {
    Track(OpenTrackMenuArgs),
    Playlist(OpenPlaylistMenuArgs),
    Album(OpenAlbumMenuArgs),
    Artist(OpenArtistMenuArgs),
}

#[derive(Clone)]
pub(crate) struct MenuController {
    inner: Arc<Mutex<MenuState>>,
    next_id: Arc<AtomicU64>,
}

#[derive(Default)]
struct MenuState {
    id: u64,
    target: Option<OpenTarget>,
    last_view: Option<ContextMenuView>,
    last_route: String,
    slice: Option<Slice<Option<ContextMenuView>>>,
}

impl MenuState {
    fn publish(&self, view: Option<ContextMenuView>) {
        if let Some(slice) = &self.slice {
            slice.set(view);
        }
    }
}

impl MenuController {
    fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(MenuState::default())),
            next_id: Arc::new(AtomicU64::new(0)),
        }
    }

    fn attach(&self, slice: Slice<Option<ContextMenuView>>) {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slice = Some(slice);
    }

    fn open_track(&self, app: &App, args: OpenTrackMenuArgs) -> bool {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let selection = app.state::<SelectionController>();
        let Some(view) =
            build_track::build_track_menu(app.store(), app.state::<Cache>(), selection, id, &args)
        else {
            self.close_if_open();
            return false;
        };
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.id > id {
            return false;
        }
        guard.id = id;
        guard.target = Some(OpenTarget::Track(args));
        guard.last_view = Some(view.clone());
        guard.publish(Some(view));
        true
    }

    fn open_playlist(&self, app: &App, args: OpenPlaylistMenuArgs) -> bool {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let Some(view) = build_playlist::build_playlist_menu(app.store(), id, &args) else {
            self.close_if_open();
            return false;
        };
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.id > id {
            return false;
        }
        guard.id = id;
        guard.target = Some(OpenTarget::Playlist(args));
        guard.last_view = Some(view.clone());
        guard.publish(Some(view));
        true
    }

    fn open_album(&self, app: &App, args: OpenAlbumMenuArgs) -> bool {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let Some(view) =
            album_menu::build_album_menu(app.store(), app.state::<Library>(), id, &args)
        else {
            self.close_if_open();
            return false;
        };
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.id > id {
            return false;
        }
        guard.id = id;
        guard.target = Some(OpenTarget::Album(args));
        guard.last_view = Some(view.clone());
        guard.publish(Some(view));
        true
    }

    fn open_artist(&self, app: &App, args: OpenArtistMenuArgs) -> bool {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let Some(view) = artist_menu::build_artist_menu(app.store(), id, &args) else {
            self.close_if_open();
            return false;
        };
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.id > id {
            return false;
        }
        guard.id = id;
        guard.target = Some(OpenTarget::Artist(args));
        guard.last_view = Some(view.clone());
        guard.publish(Some(view));
        true
    }

    pub(crate) fn close_if_open(&self) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.target.is_none() && guard.last_view.is_none() {
            return false;
        }
        guard.target = None;
        guard.last_view = None;
        guard.publish(None);
        true
    }

    fn take_target(&self, action: &str) -> Option<OpenTarget> {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let enabled = guard
            .last_view
            .as_ref()?
            .groups
            .iter()
            .flat_map(|group| &group.items)
            .any(|item| item.id == action && !item.disabled);
        if !enabled {
            return None;
        }
        let target = guard.target.take();
        guard.last_view = None;
        guard.publish(None);
        target
    }

    fn refresh(&self, app: &App) {
        let (id, target) = {
            let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(target) = guard.target.clone() else {
                return;
            };
            (guard.id, target)
        };
        let next = match &target {
            OpenTarget::Track(args) => build_track::build_track_menu(
                app.store(),
                app.state::<Cache>(),
                app.state::<SelectionController>(),
                id,
                args,
            ),
            OpenTarget::Playlist(args) => {
                build_playlist::build_playlist_menu(app.store(), id, args)
            }
            OpenTarget::Album(args) => {
                album_menu::build_album_menu(app.store(), app.state::<Library>(), id, args)
            }
            OpenTarget::Artist(args) => artist_menu::build_artist_menu(app.store(), id, args),
        };
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.id != id || guard.last_view == next {
            return;
        }
        if next.is_none() {
            guard.target = None;
        }
        guard.last_view = next.clone();
        guard.publish(next);
    }

    fn seed_route(&self, store: &Store) {
        let route = read_route(store);
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .last_route = route;
    }

    fn on_route(&self, store: &Store) {
        let route = read_route(store);
        let changed = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            if guard.last_route == route {
                false
            } else {
                guard.last_route = route;
                true
            }
        };
        if changed {
            self.close_if_open();
        }
    }
}

fn read_route(store: &Store) -> String {
    store
        .get(UI_ROUTE_KEY)
        .and_then(|s| {
            s.value
                .get("pathname")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_default()
}

pub(crate) fn register(app: &mut Builder) -> Slice<Option<ContextMenuView>> {
    let slice = app.slice(UI_CONTEXT_MENU_KEY, None::<ContextMenuView>);
    app.provide(MenuController::new());
    app.method("ui.menu_open_track", open_track);
    app.method("ui.menu_open_playlist", open_playlist);
    app.method("ui.menu_open_album", open_album);
    app.method("ui.menu_open_artist", open_artist);
    app.method("ui.menu_close", close_menu);
    app.method("ui.menu_run", run_menu);
    app.method("ui.menu_copy_done", copy_done);
    slice
}

pub(crate) fn bind(app: &App, slice: Slice<Option<ContextMenuView>>) -> AbortHandle {
    let app_bg = app.clone();
    let controller = app.state::<MenuController>().clone();
    controller.attach(slice);
    controller.seed_route(app.store());
    let drawing = app.watch_drawing();

    app.runtime()
        .spawn(async move {
            let store = app_bg.store().clone();
            run_projection(store.clone(), drawing, move |batch| {
                let (route_hit, data_hit) = match &batch {
                    Batch::All => (true, true),
                    Batch::Keys(keys) => (
                        keys.iter().any(|k| k == UI_ROUTE_KEY),
                        keys.iter().any(|k| is_menu_data_key(k)),
                    ),
                };
                if route_hit {
                    controller.on_route(&store);
                }
                if data_hit {
                    controller.refresh(&app_bg);
                }
            })
            .await;
        })
        .abort_handle()
}

fn is_menu_data_key(key: &str) -> bool {
    matches!(
        key,
        BLOCKED_KEY
            | QUEUE_KEY
            | UI_SELECTION_KEY
            | sc_cache::SAVED_KEY
            | sc_api::HOSTS_KEY
            | sc_settings::SLICE_KEY
            | scd_settings::SLICE_KEY
    ) || key.starts_with("reaction:")
}

async fn open_track(app: App, args: OpenTrackMenuArgs) -> Result<bool, RpcError> {
    crate::ui_hover::stop_hover(&app, true).await;
    Ok(app.state::<MenuController>().open_track(&app, args))
}

async fn open_playlist(app: App, args: OpenPlaylistMenuArgs) -> Result<bool, RpcError> {
    crate::ui_hover::stop_hover(&app, true).await;
    Ok(app.state::<MenuController>().open_playlist(&app, args))
}

async fn open_album(app: App, args: OpenAlbumMenuArgs) -> Result<bool, RpcError> {
    crate::ui_hover::stop_hover(&app, true).await;
    Ok(app.state::<MenuController>().open_album(&app, args))
}

async fn open_artist(app: App, args: OpenArtistMenuArgs) -> Result<bool, RpcError> {
    crate::ui_hover::stop_hover(&app, true).await;
    Ok(app.state::<MenuController>().open_artist(&app, args))
}

async fn close_menu(app: App, _: ()) -> Result<bool, RpcError> {
    Ok(app.state::<MenuController>().close_if_open())
}

async fn run_menu(app: App, args: RunMenuArgs) -> Result<MenuRunOutcome, RpcError> {
    let Some(target) = app.state::<MenuController>().take_target(&args.id) else {
        return Ok(MenuRunOutcome::default());
    };
    match target {
        OpenTarget::Track(track_args) => {
            actions_track::run_track_action(&app, &track_args, &args.id).await
        }
        OpenTarget::Playlist(pl_args) => {
            actions_playlist::run_playlist_action(&app, &pl_args, &args.id).await
        }
        OpenTarget::Album(alb_args) => {
            album_menu::run_album_action(&app, &alb_args, &args.id).await
        }
        OpenTarget::Artist(art_args) => {
            artist_menu::run_artist_action(&app, &art_args, &args.id).await
        }
    }
}

async fn copy_done(app: App, args: MenuCopyDoneArgs) -> Result<(), RpcError> {
    if !args.ok {
        push_toast(&app, ToastTone::Bad, "menu.copy_failed", None);
        return Ok(());
    }
    let key = match args.kind {
        MenuCopyKind::Link => "menu.link_copied",
        MenuCopyKind::Label => "menu.label_copied",
    };
    push_toast(&app, ToastTone::Ok, key, None);
    Ok(())
}
