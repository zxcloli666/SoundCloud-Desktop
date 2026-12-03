mod build;
pub(crate) mod display;
mod layout;
mod play;
mod types;

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Change, Slice, Store};
use sc_library::{Library, ListKey};
use sc_lyrics::Lyrics;
use sc_rpc::RpcError;
use scd_settings::DesktopSettings;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use self::build::{
    build_archive_view, build_moments_view, build_releases_view, build_shelf_view,
    build_up_next_view, build_wave_view,
};
use self::layout::{build_layout_view, read_slice, tab_list_key};
pub use self::types::{
    HomeArchiveShelf, HomeArchiveView, HomeBlock, HomeBlockEntry, HomeLayoutView, HomeMomentsView,
    HomeMountArgs, HomePlayShelfArgs, HomePlayStationRowArgs, HomeReleasesView, HomeShelfArgs,
    HomeShelfItem, HomeShelfItemKind, HomeShelfKind, HomeShelfView, HomeStationEntry,
    HomeToggleBlockArgs, HomeToggleStationArgs, HomeUpNextItem, HomeUpNextView, HomeWaveRow,
    HomeWaveView, UI_HOME_ARCHIVE_KEY, UI_HOME_LAYOUT_KEY, UI_HOME_MOMENTS_KEY,
    UI_HOME_RELEASES_KEY, UI_HOME_SHELF_KEY, UI_HOME_UP_NEXT_KEY, UI_HOME_WAVE_KEY,
};

pub struct HomeSlices {
    layout: Slice<HomeLayoutView>,
    wave: Slice<HomeWaveView>,
    up_next: Slice<HomeUpNextView>,
    shelf: Slice<HomeShelfView>,
    moments: Slice<HomeMomentsView>,
    releases: Slice<HomeReleasesView>,
    archive: Slice<HomeArchiveView>,
}

#[derive(Default)]
struct MountState {
    mounted: bool,
    opened: HashSet<ListKey>,
}

#[derive(Clone)]
struct HomeController {
    mount: Arc<Mutex<MountState>>,
}

impl HomeController {
    fn sync_opened(&self, store: &Store, library: &Library, lyrics: &Lyrics) {
        let desired = {
            let guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
            if !guard.mounted {
                HashSet::new()
            } else {
                desired_lists(store)
            }
        };
        let (to_open, to_close) = {
            let mut guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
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
        let mounted = self
            .mount
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mounted;
        lyrics.follow(mounted);
    }

    fn set_mounted(&self, mounted: bool, store: &Store, library: &Library, lyrics: &Lyrics) {
        {
            let mut guard = self.mount.lock().unwrap_or_else(PoisonError::into_inner);
            guard.mounted = mounted;
        }
        self.sync_opened(store, library, lyrics);
    }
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
    };
    app.provide(HomeController {
        mount: Arc::new(Mutex::new(MountState::default())),
    });
    app.method("ui.home_mount", home_mount);
    app.method("ui.home_play_wave", play::play_wave);
    app.method("ui.home_play_station_row", play::play_station_row);
    app.method("ui.home_play_shelf", play::play_shelf);
    app.method("ui.home_queue_releases", play::queue_releases);
    app.method("ui.home_refresh_wave", play::refresh_wave);
    app.method("ui.home_refresh_shelf", play::refresh_shelf);
    app.method("ui.home_more_shelf", play::more_shelf);
    app.method("ui.home_toggle_block", play::toggle_block);
    app.method("ui.home_reset_blocks", play::reset_blocks);
    app.method("ui.home_toggle_station", play::toggle_station);
    app.method("ui.home_reset_stations", play::reset_stations);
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
    let mut last_moments = build_moments_view(&store);
    let mut last_releases = build_releases_view(&store, &last_layout);
    let mut last_archive = build_archive_view(&store);
    let mut bus = store.bus().subscribe();

    app.runtime()
        .spawn(async move {
            loop {
                let key = match bus.recv().await {
                    Ok(Change::Slice(changed)) => Some(changed.key.to_string()),
                    Ok(Change::Event(_)) => continue,
                    Err(RecvError::Closed) => return,
                    Err(RecvError::Lagged(_)) => None,
                };
                let all = key.is_none();
                let k = key.as_deref().unwrap_or("");
                let layout_hit = all || k == scd_settings::SLICE_KEY || k == sc_auth::SLICE_KEY;
                if layout_hit {
                    let next = build_layout_view(&store);
                    if next != last_layout {
                        slices.layout.set(next.clone());
                        last_layout = next;
                    }
                    controller.sync_opened(&store, &library, &lyrics);
                }
                if all
                    || layout_hit
                    || k == sc_library::HOME_KEY
                    || k == ListKey::HomeWave.family_key()
                    || entity_hit(k, last_wave.rows.iter().map(|r| r.urn.as_str()))
                {
                    let next = build_wave_view(&store, &last_layout);
                    if next != last_wave {
                        slices.wave.set(next.clone());
                        last_wave = next;
                    }
                }
                if all
                    || k == sc_player::QUEUE_KEY
                    || entity_hit(k, last_up_next.items.iter().map(|i| i.urn.as_str()))
                {
                    let next = build_up_next_view(&store);
                    if next != last_up_next {
                        slices.up_next.set(next.clone());
                        last_up_next = next;
                    }
                }
                if all
                    || layout_hit
                    || is_shelf_source(k)
                    || entity_hit(k, last_shelf.items.iter().map(|i| i.urn.as_str()))
                {
                    let next = build_shelf_view(&store, &last_layout);
                    if next != last_shelf {
                        slices.shelf.set(next.clone());
                        last_shelf = next;
                    }
                }
                if all || k == ListKey::MomentsTeaser.family_key() || k.starts_with("track:") {
                    let next = build_moments_view(&store);
                    if next != last_moments {
                        slices.moments.set(next.clone());
                        last_moments = next;
                    }
                }
                if all || layout_hit || k == ListKey::Releases.family_key() {
                    let next = build_releases_view(&store, &last_layout);
                    if next != last_releases {
                        slices.releases.set(next.clone());
                        last_releases = next;
                    }
                }
                if all || is_archive_source(k) {
                    let next = build_archive_view(&store);
                    if next != last_archive {
                        slices.archive.set(next.clone());
                        last_archive = next;
                    }
                }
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
