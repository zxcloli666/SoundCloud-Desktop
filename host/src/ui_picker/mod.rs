mod rpc;
mod types;

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Change, Slice};
use sc_library::{Library, ListKey, search_key};
use sc_settings::{PlaylistPlace as SettingsPlace, Settings};
use serde_json::Value;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

pub use self::types::{
    PickerCreateArgs, PickerPlaceArgs, PickerPlaylistItem, PickerQueryArgs, PickerToggleArgs,
    PlaylistPickerView, UI_PLAYLIST_PICKER_KEY,
};
use crate::tray::OPEN_PLAYLIST_PICKER_EVENT;
use crate::ui_collection::helpers::{non_empty, set_if_changed};
use crate::ui_library::display::read_playlist_item;
use crate::ui_library::layout::{read_list, read_slice};

#[derive(Default)]
pub(crate) struct State {
    session: u64,
    pub(crate) track_urn: Option<String>,
    pub(crate) query: String,
    pub(crate) busy: HashSet<String>,
    pub(crate) creating: bool,
    pub(crate) opened: HashSet<ListKey>,
}

impl State {
    fn reset(&mut self, urn: Option<String>) {
        self.session = self.session.wrapping_add(1);
        self.track_urn = urn;
        self.query.clear();
        self.busy.clear();
        self.creating = false;
    }

    fn finish(&mut self, session: u64, playlist: Option<&str>) -> bool {
        if self.session != session {
            return false;
        }
        match playlist {
            Some(id) => self.busy.remove(id),
            None => std::mem::take(&mut self.creating),
        }
    }
}

#[derive(Clone)]
pub(crate) struct PickerController {
    pub(crate) state: Arc<Mutex<State>>,
    pub(crate) slice: Slice<PlaylistPickerView>,
}

impl PickerController {
    pub(crate) fn open(&self, app: &App, urn: String) {
        {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            g.reset(Some(urn));
        }
        self.sync(app);
    }

    pub(crate) fn close(&self, app: &App) {
        {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            g.reset(None);
        }
        self.sync(app);
    }

    fn finish(&self, app: &App, session: u64, playlist: Option<&str>) {
        let changed = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .finish(session, playlist);
        if changed {
            self.sync(app);
        }
    }

    pub(crate) fn sync(&self, app: &App) {
        let library = app.state::<Library>();
        let store = app.store();
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let (track_urn, query, busy, creating) = (
            g.track_urn.clone(),
            g.query.clone(),
            g.busy.clone(),
            g.creating,
        );
        let mut desired = HashSet::new();
        if let Some(urn) = &track_urn {
            desired.insert(ListKey::MyPlaylists);
            desired.insert(ListKey::PlaylistsWith { urn: urn.clone() });
        }
        for key in desired.difference(&g.opened) {
            library.open(key.clone());
        }
        for key in g.opened.difference(&desired) {
            library.close(key);
        }
        g.opened = desired;

        let Some(urn) = track_urn else {
            set_if_changed(&self.slice, PlaylistPickerView::default());
            return;
        };

        let mine = read_list(store, &ListKey::MyPlaylists);
        let with = read_list(store, &ListKey::PlaylistsWith { urn: urn.clone() });
        let holders: HashSet<&str> = with.items.iter().map(String::as_str).collect();
        let trimmed = query.trim();
        let urns = if trimmed.is_empty() {
            mine.items.clone()
        } else {
            library.filter(&ListKey::MyPlaylists, trimmed)
        };
        let qk = search_key(trimmed);
        let mut taken = false;
        let mut playlists = Vec::with_capacity(urns.len());
        for pl_urn in &urns {
            let Some(item) = read_playlist_item(store, pl_urn) else {
                continue;
            };
            if !qk.is_empty() && search_key(&item.title) == qk {
                taken = true;
            }
            playlists.push(PickerPlaylistItem {
                inside: holders.contains(pl_urn.as_str()),
                busy: busy.contains(pl_urn),
                urn: item.urn,
                title: item.title,
                cover_raw: item.cover_raw,
                track_count: item.track_count.unwrap_or(0),
                sharing: item.sharing,
            });
        }

        let (track_title, track_artist, track_cover) = store
            .get(&format!("track:{urn}"))
            .map(|s| {
                let v = &s.value;
                let title = non_empty(v.pointer("/display/title").and_then(Value::as_str))
                    .or_else(|| non_empty(v.get("title").and_then(Value::as_str)))
                    .unwrap_or_default();
                let artist = non_empty(v.pointer("/display/artist_line").and_then(Value::as_str))
                    .or_else(|| non_empty(v.pointer("/user/username").and_then(Value::as_str)))
                    .unwrap_or_default();
                let cover = non_empty(v.get("artwork_url").and_then(Value::as_str))
                    .or_else(|| non_empty(v.pointer("/user/avatar_url").and_then(Value::as_str)));
                (title, artist, cover)
            })
            .unwrap_or_default();

        let settings = read_slice::<Settings>(store, sc_settings::SLICE_KEY);
        let place = match settings.playlist_place {
            SettingsPlace::Start => "start",
            SettingsPlace::End => "end",
        };
        set_if_changed(
            &self.slice,
            PlaylistPickerView {
                open: true,
                track_urn: Some(urn),
                track_title,
                track_artist,
                track_cover,
                query,
                place: place.to_owned(),
                loading: mine.loading && mine.items.is_empty(),
                more: mine.more,
                taken,
                creating,
                playlists,
            },
        );
    }
}

pub fn register(app: &mut Builder) {
    let slice = app.slice(UI_PLAYLIST_PICKER_KEY, PlaylistPickerView::default());
    app.provide(PickerController {
        state: Arc::new(Mutex::new(State::default())),
        slice,
    });
    app.method("ui.picker_close", rpc::close);
    app.method("ui.picker_set_query", rpc::set_query);
    app.method("ui.picker_more", rpc::more);
    app.method("ui.picker_toggle", rpc::toggle);
    app.method("ui.picker_create", rpc::create);
    app.method("ui.picker_set_place", rpc::set_place);
}

pub fn bind(app: &App) -> AbortHandle {
    let app = app.clone();
    let rt = app.runtime().clone();
    let controller = app.state::<PickerController>().clone();
    let mut drawing = app.watch_drawing();
    let mut events = app.store().bus().subscribe_events();

    rt.spawn(async move {
        let mut bus = (*drawing.borrow()).then(|| app.store().bus().subscribe());
        let mut dirty = bus.is_none();
        loop {
            if let Some(rx) = bus.as_mut() {
                tokio::select! {
                    biased;
                    changed = drawing.changed() => {
                        if changed.is_err() {
                            return;
                        }
                        if !*drawing.borrow_and_update() {
                            bus = None;
                            dirty = true;
                        }
                    }
                    ev = events.recv() => match ev {
                        Ok(ev) if ev.name.as_ref() == OPEN_PLAYLIST_PICKER_EVENT => {
                            if let Some(urn) = ev.payload.get("urn").and_then(Value::as_str) {
                                controller.open(&app, urn.to_owned());
                            }
                        }
                        Ok(_) | Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => return,
                    },
                    msg = rx.recv() => match msg {
                        Ok(Change::Slice(changed)) => {
                            let is_open = controller
                                .state
                                .lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .track_urn
                                .is_some();
                            if is_open {
                                let k = changed.key.as_ref();
                                if k == "list:my_playlists"
                                    || k.starts_with("list:playlists_with:")
                                    || k.starts_with("playlist:")
                                    || k == sc_settings::SLICE_KEY
                                {
                                    controller.sync(&app);
                                }
                            }
                        }
                        Ok(Change::Event(_)) => {}
                        Err(RecvError::Closed) => return,
                        Err(RecvError::Lagged(_)) => controller.sync(&app),
                    },
                }
            } else {
                tokio::select! {
                    biased;
                    changed = drawing.changed() => {
                        if changed.is_err() {
                            return;
                        }
                        if *drawing.borrow_and_update() {
                            bus = Some(app.store().bus().subscribe());
                            if dirty {
                                dirty = false;
                                let is_open = controller
                                    .state
                                    .lock()
                                    .unwrap_or_else(PoisonError::into_inner)
                                    .track_urn
                                    .is_some();
                                if is_open {
                                    controller.sync(&app);
                                }
                            }
                        }
                    }
                    ev = events.recv() => match ev {
                        Ok(ev) if ev.name.as_ref() == OPEN_PLAYLIST_PICKER_EVENT => {
                            if let Some(urn) = ev.payload.get("urn").and_then(Value::as_str) {
                                controller.open(&app, urn.to_owned());
                            }
                        }
                        Ok(_) | Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => return,
                    },
                }
            }
        }
    })
    .abort_handle()
}

#[cfg(test)]
mod tests {
    use super::State;

    #[test]
    fn old_requests_cannot_unlock_a_reopened_picker() {
        let mut state = State::default();
        state.reset(Some("track".into()));
        let old = state.session;
        state.reset(None);
        state.reset(Some("track".into()));
        state.busy.insert("playlist".into());
        state.creating = true;
        assert!(!state.finish(old, Some("playlist")));
        assert!(!state.finish(old, None));
        assert!(state.finish(state.session, Some("playlist")));
        assert!(state.finish(state.session, None));
    }
}
