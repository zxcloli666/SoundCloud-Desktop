use std::time::{Duration, Instant};

use sc_api::{Api, Call};
use sc_app::{App, Slice};
use sc_player::Player;
use sc_rooms::Rooms;
use sc_rpc::RpcError;
use serde::Deserialize;

use super::activity_merge::merge_live_items;
use super::activity_rank::collect_rank_context;
use super::types::{HomeActivityItem, HomeActivityView, HomePlayActivityArgs};
use super::{HomeBlock, HomeController, HomeLayoutView, MountState};
use crate::ui_gate::main_visible;
use crate::ui_search::encode_uri;
use crate::ui_tags::{normalize_tag, sync_user_tags};

#[derive(Deserialize)]
struct LiveApiItem {
    #[serde(flatten)]
    item: HomeActivityItem,
    #[serde(default)]
    has_nick_style: bool,
}

#[derive(Deserialize)]
struct LiveApiResponse {
    #[serde(default)]
    items: Vec<LiveApiItem>,
}

impl MountState {
    pub(super) fn sync_activity(&mut self, layout: &HomeLayoutView) -> bool {
        let visible = layout.blocks.contains(&HomeBlock::Activity);
        if self.activity_visible == visible {
            return false;
        }
        self.activity_visible = visible;
        self.revision = self.revision.wrapping_add(1);
        self.mounted && visible
    }

    pub(super) fn activity_enabled(&self, visible: bool) -> bool {
        self.mounted && self.activity_visible && visible
    }
}

pub(super) async fn run(app: &App, slice: &Slice<HomeActivityView>) {
    let updates = async {
        let home = app.state::<HomeController>();
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = tick.tick() => {}
                _ = home.opened.notified() => {}
            }
            refresh_live_activity(app, slice).await;
        }
    };
    let presence = async {
        let mut tick = tokio::time::interval(Duration::from_secs(15));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;
            super::presence::publish(app).await;
        }
    };
    tokio::select! { _ = updates => {}, _ = presence => {} }
}

pub async fn refresh_live_activity(app: &App, slice: &Slice<HomeActivityView>) {
    let store = app.store();
    let home = app.state::<HomeController>();
    let mount = || {
        home.mount
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    };
    let revision = {
        let mut state = mount();
        if !state.activity_enabled(main_visible(app)) {
            return;
        }
        state.revision = state.revision.wrapping_add(1);
        state.revision
    };
    let started = Instant::now();
    let auth = store.get(sc_auth::SLICE_KEY);
    if !auth
        .as_ref()
        .is_some_and(|s| s.value.get("logged_in").and_then(|v| v.as_bool()) == Some(true))
    {
        slice.set_if_changed(HomeActivityView::default());
        return;
    }

    let api = app.state::<Api>();
    let rooms = app.state::<Rooms>();
    let (live_res, open_list) = tokio::join!(
        api.call::<LiveApiResponse>(Call::get("/activity/live").quiet()),
        async {
            let current = rooms.open_rooms_state();
            if current.watching {
                current
            } else {
                rooms.refresh_open().await
            }
        }
    );
    let state = mount();
    if state.revision != revision
        || !state.activity_enabled(main_visible(app))
        || auth.map(|s| s.version) != store.get(sc_auth::SLICE_KEY).map(|s| s.version)
    {
        return;
    }
    let live_items: Vec<(HomeActivityItem, bool)> = match live_res {
        Ok(res) => {
            let items: Vec<(HomeActivityItem, bool)> = res
                .items
                .into_iter()
                .map(|mut entry| {
                    entry.item.tag = entry.item.tag.take().and_then(normalize_tag);
                    (entry.item, entry.has_nick_style)
                })
                .collect();
            let tag_entries = items
                .iter()
                .map(|(item, _)| (item.user_urn.clone(), item.tag.clone()))
                .collect();
            sync_user_tags(app, tag_entries, Some(started));
            items
        }
        Err(err) => {
            tracing::debug!(error = %err, "activity live fetch failed");
            Vec::new()
        }
    };
    let rank_ctx = collect_rank_context(store);
    let items = merge_live_items(live_items, &open_list, &rank_ctx);

    slice.set_if_changed(HomeActivityView {
        items,
        loading: false,
    });
}

pub async fn refresh_activity(app: App, _: ()) -> Result<bool, RpcError> {
    super::presence::publish(&app).await;
    let slice = app.state::<Slice<HomeActivityView>>();
    refresh_live_activity(&app, slice).await;
    Ok(true)
}

pub async fn play_activity(app: App, args: HomePlayActivityArgs) -> Result<bool, RpcError> {
    let urn = args.track_urn.trim().to_string();
    if urn.is_empty() {
        return Ok(false);
    }
    let api = app.state::<Api>();
    let player = app.state::<Player>();
    let encoded = encode_uri(&urn);
    if let Ok(track) = api
        .call::<sc_model::Track>(Call::get(format!("/tracks/{encoded}")).quiet())
        .await
    {
        player.play(track.clone(), Some(vec![track]), None);
        return Ok(true);
    }
    Ok(false)
}
