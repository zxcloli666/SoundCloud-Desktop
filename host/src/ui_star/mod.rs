use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use sc_library::{Library, ListKey, USER_FAMILY};
use sc_model::UserProfile;
use sc_pay::{PaySharedView, SHARED_KEY};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

pub const UI_STAR_USERS_KEY: &str = "ui.star_users";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StarMountArgs {
    pub mounted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StarUserBrief {
    pub username: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StarUsersView {
    pub users: BTreeMap<String, StarUserBrief>,
}

#[derive(Default)]
struct State {
    mounted: bool,
    opened: HashSet<ListKey>,
}

#[derive(Clone)]
struct StarController {
    state: Arc<Mutex<State>>,
    slice: Arc<Mutex<Option<Slice<StarUsersView>>>>,
}

impl StarController {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slice: Arc::new(Mutex::new(None)),
        }
    }

    fn attach(&self, slice: Slice<StarUsersView>) {
        *self.slice.lock().unwrap_or_else(PoisonError::into_inner) = Some(slice);
    }

    fn is_mounted(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mounted
    }

    fn set_mounted(&self, app: &App, mounted: bool) {
        let changed = {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let prev = guard.mounted;
            guard.mounted = mounted;
            prev != mounted
        };
        if !mounted {
            self.sync_opened(app.state::<Library>(), HashSet::new());
            if let Some(slice) = self
                .slice
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
            {
                set_if_changed(slice, StarUsersView::default());
            }
            return;
        }
        if changed && app.drawing() {
            self.sync(app);
        }
    }

    fn sync(&self, app: &App) {
        let store = app.store();
        let ids = shared_user_ids(store);
        let desired: HashSet<ListKey> = ids
            .iter()
            .map(|id| ListKey::User { urn: user_urn(id) })
            .collect();
        self.sync_opened(app.state::<Library>(), desired);

        let mut users = BTreeMap::new();
        for id in ids {
            if let Some(brief) = read_brief(store, &user_urn(&id)) {
                users.insert(id, brief);
            }
        }
        if let Some(slice) = self
            .slice
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            set_if_changed(slice, StarUsersView { users });
        }
    }

    fn sync_opened(&self, library: &Library, desired: HashSet<ListKey>) {
        let (to_open, to_close) = {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let open: Vec<ListKey> = desired.difference(&guard.opened).cloned().collect();
            let close: Vec<ListKey> = guard.opened.difference(&desired).cloned().collect();
            guard.opened = desired;
            (open, close)
        };
        for key in to_open {
            library.open(key);
        }
        for key in to_close {
            library.close(&key);
        }
    }
}

fn user_urn(id: &str) -> String {
    if id.starts_with("soundcloud:users:") {
        id.to_owned()
    } else {
        format!("soundcloud:users:{id}")
    }
}

fn shared_user_ids(store: &Store) -> Vec<String> {
    let Some(raw) = store.get(SHARED_KEY) else {
        return Vec::new();
    };
    let Ok(shared) = serde_json::from_value::<PaySharedView>((*raw.value).clone()) else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    if let Some(owner) = shared.owner {
        for member in owner.members {
            if !member.sc_user_id.is_empty() && !ids.contains(&member.sc_user_id) {
                ids.push(member.sc_user_id);
            }
        }
    }
    if let Some(membership) = shared.member_of
        && !membership.owner_sc_user_id.is_empty()
        && !ids.contains(&membership.owner_sc_user_id)
    {
        ids.push(membership.owner_sc_user_id);
    }
    ids
}

fn read_brief(store: &Store, urn: &str) -> Option<StarUserBrief> {
    let raw = store.get(&format!("{USER_FAMILY}{urn}"))?;
    let profile: UserProfile = serde_json::from_value((*raw.value).clone()).ok()?;
    let avatar_url = profile.user.avatar_url.filter(|url| !url.trim().is_empty());
    Some(StarUserBrief {
        username: profile.user.username,
        avatar_url,
    })
}

pub fn register(app: &mut Builder) -> Slice<StarUsersView> {
    let slice = app.slice(UI_STAR_USERS_KEY, StarUsersView::default());
    app.provide(StarController::new());
    app.method(
        "ui.star_mount",
        |app: App, args: StarMountArgs| async move {
            app.state::<StarController>()
                .set_mounted(&app, args.mounted);
            Ok::<_, RpcError>(())
        },
    );
    slice
}

pub fn bind(app: &App, slice: Slice<StarUsersView>) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<StarController>().clone();
    controller.attach(slice);
    let drawing = app.watch_drawing();

    rt.spawn(async move {
        let store = app.store().clone();
        run_projection(store, drawing, move |batch| {
            if !controller.is_mounted() {
                return;
            }
            let hit = match &batch {
                Batch::All => true,
                Batch::Keys(keys) => keys
                    .iter()
                    .any(|k| k == SHARED_KEY || k.starts_with(USER_FAMILY)),
            };
            if hit {
                controller.sync(&app);
            }
        })
        .await;
    })
    .abort_handle()
}
