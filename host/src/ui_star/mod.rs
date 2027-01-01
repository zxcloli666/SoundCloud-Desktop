mod ref_link;

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use sc_library::{Library, ListKey, USER_FAMILY};
use sc_model::UserProfile;
use sc_pay::{PaySharedView, SHARED_KEY};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::capabilities::Capabilities;
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

pub(crate) use self::ref_link::ColdRefLink;

pub const UI_STAR_USERS_KEY: &str = "ui.star_users";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StarMountArgs {
    pub mounted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct StarUserBrief {
    pub username: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct StarUsersView {
    pub users: BTreeMap<String, StarUserBrief>,
}

#[derive(Default)]
struct State {
    mounted: bool,
    opened: HashSet<ListKey>,
    slice: Option<Slice<StarUsersView>>,
}

#[derive(Clone)]
struct StarController {
    state: Arc<Mutex<State>>,
}

impl StarController {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
        }
    }

    fn attach(&self, slice: Slice<StarUsersView>) {
        self.lock().slice = Some(slice);
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set_mounted(&self, app: &App, mounted: bool) {
        let mut state = self.lock();
        let changed = state.mounted != mounted;
        state.mounted = mounted;
        if !mounted {
            sync_opened(&mut state, app.state::<Library>(), HashSet::new());
            if let Some(slice) = state.slice.as_ref() {
                set_if_changed(slice, StarUsersView::default());
            }
            return;
        }
        if changed && app.drawing() {
            sync(&mut state, app);
        }
    }

    fn sync(&self, app: &App) {
        let mut state = self.lock();
        if state.mounted {
            sync(&mut state, app);
        }
    }
}

fn sync(state: &mut State, app: &App) {
    let store = app.store();
    let ids = shared_user_ids(store);
    let desired: HashSet<ListKey> = ids
        .iter()
        .map(|id| ListKey::User { urn: user_urn(id) })
        .collect();
    sync_opened(state, app.state::<Library>(), desired);

    let mut users = BTreeMap::new();
    for id in ids {
        if let Some(brief) = read_brief(store, &user_urn(&id)) {
            users.insert(id, brief);
        }
    }
    if let Some(slice) = state.slice.as_ref() {
        set_if_changed(slice, StarUsersView { users });
    }
}

fn sync_opened(state: &mut State, library: &Library, desired: HashSet<ListKey>) {
    for key in desired.difference(&state.opened) {
        library.open(key.clone());
    }
    for key in state.opened.difference(&desired) {
        library.close(key);
    }
    state.opened = desired;
}

fn user_urn(id: &str) -> String {
    if id.starts_with("soundcloud:users:") || id.starts_with("scd:users:") {
        id.to_owned()
    } else if id.starts_with("scd_") {
        format!("scd:users:{id}")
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
    let payments = app.state::<Capabilities>().is_none_or(|caps| caps.payments);
    let slice = app.slice(UI_STAR_USERS_KEY, StarUsersView::default());
    app.provide(StarController::new());
    if payments {
        app.method(
            "ui.star_mount",
            |app: App, args: StarMountArgs| async move {
                app.state::<StarController>()
                    .set_mounted(&app, args.mounted);
                Ok::<_, RpcError>(())
            },
        );
    }
    slice
}

pub fn bind(app: &App, slice: Slice<StarUsersView>) -> Vec<AbortHandle> {
    if !app.state::<Capabilities>().payments {
        return Vec::new();
    }
    let ref_task = ref_link::bind(app);
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<StarController>().clone();
    controller.attach(slice);
    let drawing = app.watch_drawing();

    let proj = rt
        .spawn(async move {
            let store = app.store().clone();
            run_projection(store, drawing, move |batch| {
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
        .abort_handle();
    vec![proj, ref_task]
}

#[cfg(test)]
mod tests {
    use super::user_urn;

    #[test]
    fn user_urn_handles_soundcloud_and_native_ids() {
        assert_eq!(user_urn("1053353218"), "soundcloud:users:1053353218");
        assert_eq!(
            user_urn("soundcloud:users:1053353218"),
            "soundcloud:users:1053353218"
        );
        assert_eq!(
            user_urn("scd_797234056932213"),
            "scd:users:scd_797234056932213"
        );
        assert_eq!(
            user_urn("scd:users:scd_797234056932213"),
            "scd:users:scd_797234056932213"
        );
    }
}
