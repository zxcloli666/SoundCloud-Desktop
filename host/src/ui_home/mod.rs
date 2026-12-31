mod activity;
mod activity_merge;
mod activity_rank;
#[cfg(test)]
mod activity_tests;
mod build;
pub(crate) mod display;
mod layout;
mod play;
mod presence;
mod types;

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice, Store};
use sc_library::{Library, ListKey};
use sc_lyrics::Lyrics;
use sc_rpc::RpcError;
use scd_settings::DesktopSettings;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, main_visible, run_projection_with_pause};

use self::build::{
    build_archive_view, build_moments_view, build_releases_view, build_shelf_view,
    build_up_next_view, build_wave_view,
};
use self::layout::{build_layout_view, read_slice, tab_list_key};
pub use self::types::{
    HomeActivityItem, HomeActivityView, HomeArchiveShelf, HomeArchiveView, HomeBlock,
    HomeLayoutView, HomeMomentsView, HomeMountArgs, HomePlayActivityArgs, HomePlayShelfArgs,
    HomePlayStationRowArgs, HomeReleasesView, HomeShelfArgs, HomeShelfItem, HomeShelfItemKind,
    HomeShelfKind, HomeShelfView, HomeStationEntry, HomeUpNextItem, HomeUpNextView, HomeWaveRow,
    HomeWaveView, UI_HOME_ACTIVITY_KEY, UI_HOME_ARCHIVE_KEY, UI_HOME_LAYOUT_KEY,
    UI_HOME_MOMENTS_KEY, UI_HOME_RELEASES_KEY, UI_HOME_SHELF_KEY, UI_HOME_UP_NEXT_KEY,
    UI_HOME_WAVE_KEY,
};

type SharedPresence = tokio::sync::Mutex<presence::PresenceTracker>;

pub struct HomeSlices {
    layout: Slice<HomeLayoutView>,
    wave: Slice<HomeWaveView>,
    up_next: Slice<HomeUpNextView>,
    shelf: Slice<HomeShelfView>,
    moments: Slice<HomeMomentsView>,
    releases: Slice<HomeReleasesView>,
    archive: Slice<HomeArchiveView>,
    activity: Slice<HomeActivityView>,
}

#[derive(Default)]
struct MountState {
    mounted: bool,
    activity_visible: bool,
    revision: u64,
    opened: HashSet<ListKey>,
}

#[derive(Clone)]
struct HomeController {
    mount: Arc<Mutex<MountState>>,
    opened: Arc<tokio::sync::Notify>,
}

impl HomeController {
    fn sync_opened(
        &self,
        store: &Store,
        library: &Library,
        lyrics: &Lyrics,
        layout: &HomeLayoutView,
    ) {
        let mut guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.sync_activity(layout) {
            self.opened.notify_one();
        }
        sync_locked(&mut guard, store, library, lyrics);
    }

    fn set_mounted(&self, mounted: bool, store: &Store, library: &Library, lyrics: &Lyrics) {
        let mut guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
        if mounted != guard.mounted {
            guard.revision = guard.revision.wrapping_add(1);
        }
        if mounted && !guard.mounted {
            self.opened.notify_one();
        }
        guard.mounted = mounted;
        sync_locked(&mut guard, store, library, lyrics);
    }
}

fn sync_locked(guard: &mut MountState, store: &Store, library: &Library, lyrics: &Lyrics) {
    let desired = if guard.mounted {
        desired_lists(store)
    } else {
        HashSet::new()
    };
    for key in desired.difference(&guard.opened) {
        library.open(key.clone());
    }
    for key in guard.opened.difference(&desired) {
        library.close(key);
    }
    guard.opened = desired;
    lyrics.follow(guard.mounted);
}

pub fn register(app: &mut Builder) -> HomeSlices {
    let store = app.store().clone();
    let initial_layout = build_layout_view(&store);
    let slices = HomeSlices {
        layout: app.slice(UI_HOME_LAYOUT_KEY, initial_layout.clone()),
        wave: app.slice(UI_HOME_WAVE_KEY, build_wave_view(&store, &initial_layout)),
        up_next: app.slice(UI_HOME_UP_NEXT_KEY, build_up_next_view(&store)),
        shelf: app.slice(UI_HOME_SHELF_KEY, build_shelf_view(&store, &initial_layout)),
        moments: app.slice(UI_HOME_MOMENTS_KEY, build_moments_view(&store)),
        releases: app.slice(
            UI_HOME_RELEASES_KEY,
            build_releases_view(&store, &initial_layout),
        ),
        archive: app.slice(UI_HOME_ARCHIVE_KEY, build_archive_view(&store)),
        activity: app.slice(UI_HOME_ACTIVITY_KEY, HomeActivityView::default()),
    };
    app.provide(slices.activity.clone());
    app.provide(SharedPresence::default());
    app.provide(HomeController {
        mount: Arc::new(Mutex::new(MountState {
            activity_visible: initial_layout.blocks.contains(&HomeBlock::Activity),
            ..MountState::default()
        })),
        opened: Arc::default(),
    });
    app.method("ui.home_mount", home_mount);
    app.method("ui.home_play_wave", play::play_wave);
    app.method("ui.home_play_station_row", play::play_station_row);
    app.method("ui.home_play_shelf", play::play_shelf);
    app.method("ui.home_queue_releases", play::queue_releases);
    app.method("ui.home_refresh_wave", play::refresh_wave);
    app.method("ui.home_refresh_station", play::refresh_station);
    app.method("ui.home_refresh_shelf", play::refresh_shelf);
    app.method("ui.home_more_shelf", play::more_shelf);
    app.method("ui.home_refresh_activity", activity::refresh_activity);
    app.method("ui.home_play_activity", activity::play_activity);
    slices
}

pub fn bind(app: &App, slices: HomeSlices) -> AbortHandle {
    let store = app.store().clone();
    let library = app.state::<Library>().clone();
    let lyrics = app.state::<Lyrics>().clone();
    let controller = app.state::<HomeController>().clone();
    let mut last_layout = build_layout_view(&store);
    let mut last_wave = build_wave_view(&store, &last_layout);
    let mut last_up_next = build_up_next_view(&store);
    let mut last_shelf = build_shelf_view(&store, &last_layout);
    let drawing = app.watch_drawing();

    let activity_app = app.clone();
    let activity_slice = slices.activity.clone();
    app.runtime()
        .spawn(async move {
            let visible = AtomicBool::new(main_visible(&activity_app));
            let projection = run_projection_with_pause(
                store.clone(),
                drawing,
                |batch| {
                    let (all, keys) = match &batch {
                        Batch::All => (true, &[][..]),
                        Batch::Keys(list) => (false, list.as_slice()),
                    };
                    let any = |pred: &dyn Fn(&str) -> bool| all || keys.iter().any(|k| pred(k));
                    let layout_hit =
                        any(&|k| k == scd_settings::SLICE_KEY || k == sc_auth::SLICE_KEY);
                    let mut current_visible = visible.load(Ordering::Relaxed);
                    let reopened = batch.main_reopened(&activity_app, &mut current_visible);
                    visible.store(current_visible, Ordering::Relaxed);
                    if reopened || all || keys.iter().any(|k| k == sc_auth::SLICE_KEY) {
                        controller.opened.notify_one();
                    }
                    if layout_hit {
                        if slices
                            .layout
                            .set_if_changed(build_layout_view(&store))
                            .is_some()
                        {
                            let previous = last_layout.authenticated;
                            last_layout = slices.layout.get();
                            if last_layout.authenticated != previous {
                                slices.activity.set_if_changed(HomeActivityView::default());
                                controller.opened.notify_one();
                            }
                        }
                        controller.sync_opened(&store, &library, &lyrics, &last_layout);
                    }
                    if (layout_hit
                        || any(&|k| {
                            k == sc_library::HOME_KEY
                                || k == ListKey::HomeWave.family_key()
                                || entity_hit(k, last_wave.rows.iter().map(|r| r.urn.as_str()))
                        }))
                        && slices
                            .wave
                            .set_if_changed(build_wave_view(&store, &last_layout))
                            .is_some()
                    {
                        last_wave = slices.wave.get();
                    }
                    if any(&|k| {
                        k == sc_player::QUEUE_KEY
                            || entity_hit(k, last_up_next.items.iter().map(|i| i.urn.as_str()))
                    }) && slices
                        .up_next
                        .set_if_changed(build_up_next_view(&store))
                        .is_some()
                    {
                        last_up_next = slices.up_next.get();
                    }
                    if (layout_hit
                        || any(&|k| {
                            is_shelf_source(k)
                                || entity_hit(k, last_shelf.items.iter().map(|i| i.urn.as_str()))
                        }))
                        && slices
                            .shelf
                            .set_if_changed(build_shelf_view(&store, &last_layout))
                            .is_some()
                    {
                        last_shelf = slices.shelf.get();
                    }
                    if any(&|k| k == ListKey::MomentsTeaser.family_key() || k.starts_with("track:"))
                    {
                        slices.moments.set_if_changed(build_moments_view(&store));
                    }
                    if layout_hit || any(&|k| k == ListKey::Releases.family_key()) {
                        slices
                            .releases
                            .set_if_changed(build_releases_view(&store, &last_layout));
                    }
                    if any(&is_archive_source) {
                        slices.archive.set_if_changed(build_archive_view(&store));
                    }
                },
                || {
                    visible.store(false, Ordering::Relaxed);
                },
            );
            tokio::select! {
                _ = projection => {},
                _ = activity::run(&activity_app, &activity_slice) => {}
            }
        })
        .abort_handle()
}

async fn home_mount(app: App, args: HomeMountArgs) -> Result<(), RpcError> {
    let controller = app.state::<HomeController>().clone();
    let library = app.state::<Library>().clone();
    let lyrics = app.state::<Lyrics>().clone();
    controller.set_mounted(args.mounted, app.store(), &library, &lyrics);
    Ok(())
}

fn desired_lists(store: &Store) -> HashSet<ListKey> {
    let layout = build_layout_view(store);
    let mut keys = HashSet::new();
    if !layout.authenticated {
        return keys;
    }
    let settings = read_slice::<DesktopSettings>(store, scd_settings::SLICE_KEY);
    for block in &layout.blocks {
        match block {
            HomeBlock::River => {
                keys.insert(ListKey::HomeWave);
            }
            HomeBlock::Activity => {}
            HomeBlock::Moments => {
                keys.insert(ListKey::MomentsTeaser);
            }
            HomeBlock::Shelf => {
                if layout.premium {
                    keys.insert(ListKey::Releases);
                }
                if settings.home_shelf_open {
                    let tab_key = tab_list_key(settings.home_shelf_tab);
                    if tab_key != ListKey::Releases || layout.premium {
                        keys.insert(tab_key);
                    }
                }
            }
            HomeBlock::Releases => {
                if layout.premium {
                    keys.insert(ListKey::Releases);
                }
            }
            HomeBlock::Superlikes => {
                keys.insert(ListKey::Superlikes);
            }
            HomeBlock::Likes => {
                keys.insert(ListKey::Likes);
            }
            HomeBlock::Recommended => {
                keys.insert(ListKey::DiscoverFeed);
            }
        }
    }
    keys
}

fn is_shelf_source(key: &str) -> bool {
    key == ListKey::Likes.family_key()
        || key == ListKey::Superlikes.family_key()
        || key == ListKey::Releases.family_key()
        || key == ListKey::Followings.family_key()
        || key == ListKey::LikedPlaylists.family_key()
        || key == ListKey::History.family_key()
        || key.starts_with("history:")
}

fn is_archive_source(key: &str) -> bool {
    key == ListKey::Superlikes.family_key()
        || key == ListKey::Likes.family_key()
        || key == ListKey::DiscoverFeed.family_key()
}

fn entity_hit<'a>(key: &str, mut urns: impl Iterator<Item = &'a str>) -> bool {
    let Some(urn) = key
        .strip_prefix("track:")
        .or_else(|| key.strip_prefix("rating:"))
        .or_else(|| key.strip_prefix("user:"))
        .or_else(|| key.strip_prefix("playlist:"))
    else {
        return false;
    };
    urns.any(|known| known == urn)
}
