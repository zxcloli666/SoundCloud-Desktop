use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use sc_cache::Cache;
use sc_library::{BLOCKED_KEY, BlockKind, BlockedArtist, Library};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};
use crate::ui_menu::track_meta::{read_blocked, track_block_targets};
use crate::ui_selection::read_track_entity;
use crate::ui_shell::{ToastTone, push_toast};

pub const UI_PLAYER_BLOCK_KEY: &str = "ui.player_block";

const PLAYER_NOW_KEY: &str = "player.now";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlayerBlockTargetView {
    pub kind: BlockKind,
    pub id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub blocked: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlayerBlockView {
    pub open: bool,
    pub track_urn: Option<String>,
    pub targets: Vec<PlayerBlockTargetView>,
    pub busy_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlayerToggleBlockArgs {
    pub kind: BlockKind,
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlayerBlockOpenArgs {
    pub open: bool,
}

#[derive(Default)]
struct BlockState {
    open: bool,
    busy: Option<String>,
    slice: Option<Slice<PlayerBlockView>>,
}

#[derive(Clone, Default)]
pub(crate) struct BlockController {
    inner: Arc<Mutex<BlockState>>,
}

impl BlockController {
    fn attach(&self, slice: Slice<PlayerBlockView>) {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .slice = Some(slice);
    }

    pub(crate) fn close_if_open(&self, app: &App) -> bool {
        let had = {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            let was = guard.open;
            guard.open = false;
            was
        };
        if had {
            self.publish(app);
        }
        had
    }

    fn set_open(&self, app: &App, open: bool) {
        {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.open = open;
        }
        self.publish(app);
    }

    fn set_busy(&self, app: &App, value: Option<String>) {
        {
            let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            guard.busy = value;
        }
        self.publish(app);
    }

    fn publish(&self, app: &App) {
        let (want_open, busy, slice) = {
            let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            (guard.open, guard.busy.clone(), guard.slice.clone())
        };
        let Some(slice) = slice else {
            return;
        };
        let view = build_block_view(app.store(), app.state::<Cache>(), want_open, busy);
        if want_open && !view.open {
            self.inner
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .open = false;
        }
        set_if_changed(&slice, view);
    }
}

pub(crate) fn register(app: &mut Builder) -> Slice<PlayerBlockView> {
    let slice = app.slice(UI_PLAYER_BLOCK_KEY, PlayerBlockView::default());
    app.provide(BlockController::default());
    app.method("ui.player_toggle_block", toggle_block)
        .method("ui.player_block_set_open", set_block_open);
    slice
}

pub(crate) fn bind(app: &App, slice: Slice<PlayerBlockView>) -> AbortHandle {
    let app_bg = app.clone();
    let controller = app.state::<BlockController>().clone();
    controller.attach(slice);
    controller.publish(&app_bg);
    let drawing = app.watch_drawing();

    app.runtime()
        .spawn(async move {
            let store = app_bg.store().clone();
            let mut last_urn = read_now_urn(&store);
            run_projection(store.clone(), drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys.iter().any(|k| {
                        k == PLAYER_NOW_KEY
                            || k == BLOCKED_KEY
                            || last_urn
                                .as_deref()
                                .is_some_and(|u| k.strip_prefix("track:") == Some(u))
                    }),
                };
                if hit {
                    let next_urn = read_now_urn(&store);
                    if next_urn != last_urn {
                        last_urn = next_urn;
                        controller.close_if_open(&app_bg);
                    }
                    controller.publish(&app_bg);
                }
            })
            .await;
        })
        .abort_handle()
}

fn read_now_urn(store: &Store) -> Option<String> {
    store
        .get(PLAYER_NOW_KEY)?
        .value
        .get("track")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

fn build_block_view(
    store: &Store,
    cache: &Cache,
    want_open: bool,
    busy_id: Option<String>,
) -> PlayerBlockView {
    let Some(urn) = read_now_urn(store) else {
        return PlayerBlockView {
            open: false,
            track_urn: None,
            targets: Vec::new(),
            busy_id,
        };
    };
    let Some(track) = read_track_entity(store, cache, &urn) else {
        return PlayerBlockView {
            open: false,
            track_urn: Some(urn),
            targets: Vec::new(),
            busy_id,
        };
    };
    let blocked = read_blocked(store);
    let targets: Vec<PlayerBlockTargetView> = track_block_targets(&track)
        .into_iter()
        .map(|spec| {
            let is_blocked = blocked
                .iter()
                .any(|b| b.kind == spec.kind && b.id == spec.id);
            PlayerBlockTargetView {
                kind: spec.kind,
                id: spec.id,
                name: spec.name,
                avatar_url: spec.avatar_url,
                blocked: is_blocked,
            }
        })
        .collect();
    PlayerBlockView {
        open: want_open && !targets.is_empty(),
        track_urn: Some(urn),
        targets,
        busy_id,
    }
}

async fn set_block_open(app: App, args: PlayerBlockOpenArgs) -> Result<(), RpcError> {
    app.state::<BlockController>().set_open(&app, args.open);
    Ok(())
}

async fn toggle_block(app: App, args: PlayerToggleBlockArgs) -> Result<bool, RpcError> {
    let Some(urn) = read_now_urn(app.store()) else {
        return Ok(false);
    };
    let Some(track) = read_track_entity(app.store(), app.state::<Cache>(), &urn) else {
        return Ok(false);
    };
    let Some(target) = track_block_targets(&track)
        .into_iter()
        .find(|t| t.kind == args.kind && t.id == args.id)
    else {
        return Ok(false);
    };
    let key = format!(
        "{}:{}",
        match args.kind {
            BlockKind::Artist => "artist",
            BlockKind::User => "user",
        },
        args.id
    );
    let controller = app.state::<BlockController>().clone();
    controller.set_busy(&app, Some(key));
    let blocked = read_blocked(app.store());
    let was_blocked = blocked
        .iter()
        .any(|b| b.kind == target.kind && b.id == target.id);
    let library = app.state::<Library>();
    let ok = if was_blocked {
        library.unblock(target.kind, &target.id).await
    } else {
        library
            .block(BlockedArtist {
                kind: target.kind,
                id: target.id,
                name: target.name.clone(),
                avatar_url: target.avatar_url,
                sc_user_ids: target.sc_user_ids,
                created_at: None,
            })
            .await
    };
    controller.set_busy(&app, None);
    if ok {
        let toast_key = if was_blocked {
            "people.unblocked"
        } else {
            "people.blocked"
        };
        push_toast(&app, ToastTone::Ok, toast_key, Some(target.name));
    } else {
        push_toast(&app, ToastTone::Bad, "people.block_failed", None);
    }
    Ok(ok)
}
