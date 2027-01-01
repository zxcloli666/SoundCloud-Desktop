use std::path::PathBuf;
use std::sync::Arc;

use sc_cache::Cache;
use sc_import::Import;
use sc_library::Library;
use sc_net::Net;
use sc_pay::Pay;
use sc_player::Player;
use sc_rooms::Rooms;
use sc_settings::SettingsHandle;
use scd_native_ui::LocalCoverFn;
use scd_tray::{MenuQuality, NativeMenuAction, VisibilityCallback};

use crate::host::Host;
use crate::tray_state::{map_stream_quality, uq_allowed_of};

const LOCAL_COVER_PREFIX: &str = "/m/local/";
const LOCAL_COVER_SUFFIX: &str = "/cover";

impl Host {
    pub fn net(&self) -> Net {
        self.app.state::<Net>().clone()
    }

    pub fn sync_tray_menu_activity(&self) {
        crate::ui_activity::refresh(&self.app);
    }

    pub fn native_menu_local_cover(&self) -> LocalCoverFn {
        let covers_dir = sc_local::covers_dir(&self.app.config().data_dir);
        Arc::new(move |raw: &str| {
            let id = raw
                .strip_prefix(LOCAL_COVER_PREFIX)
                .and_then(|rest| rest.strip_suffix(LOCAL_COVER_SUFFIX))
                .unwrap_or(raw);
            if id.is_empty() || !id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
                return None;
            }
            for ext in ["jpg", "jpeg", "png", "webp"] {
                let candidate: PathBuf = covers_dir.join(format!("{id}.{ext}"));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            None
        })
    }

    pub fn attach_tray_menu_with_callback(
        &self,
        raw_handle: isize,
        on_visibility: VisibilityCallback,
    ) {
        let app = self.app.clone();
        self.tray().attach_menu_window(
            raw_handle,
            Some(Arc::new(move |visible| {
                app.set_surface("tray_menu", visible);
                on_visibility(visible);
            })),
        );
    }

    pub fn execute_tray_menu_action(&self, action: NativeMenuAction) {
        let app = &self.app;
        let rt = app.runtime();
        match action {
            NativeMenuAction::OpenApp => {
                self.tray().show_window();
                self.tray().hide_menu();
            }
            NativeMenuAction::InstallUpdate => {
                let _ = self.updater().install();
                self.tray().hide_menu();
            }
            NativeMenuAction::OpenRoute(route) => {
                self.tray().open_route(route);
            }
            NativeMenuAction::PlayMyWave => {
                let library = app.state::<Library>().clone();
                rt.spawn(async move {
                    let _ = library.play_featured().await;
                });
            }
            NativeMenuAction::ToggleLike { urn, on } => {
                let app = app.clone();
                rt.spawn(async move {
                    crate::track_download::like_track(&app, &urn, on).await;
                });
            }
            NativeMenuAction::Prev => app.state::<Player>().prev(),
            NativeMenuAction::TogglePlay => app.state::<Player>().toggle(),
            NativeMenuAction::Next => app.state::<Player>().next(),
            NativeMenuAction::Seek(pos) => app.state::<Player>().seek(pos),
            NativeMenuAction::CancelBulk => app.state::<Cache>().cancel_bulk_cache(),
            NativeMenuAction::OpenImportDialog => {
                app.state::<Import>().open_dialog(None);
                self.tray().show_window();
                self.tray().hide_menu();
            }
            NativeMenuAction::CancelImport => app.state::<Import>().stop(),
            NativeMenuAction::CancelExport => app.state::<Library>().cancel_export(),
            NativeMenuAction::CancelUpload(id) => app.state::<Library>().cancel_upload(&id),
            NativeMenuAction::RetryUpload(id) => {
                let _ = app.state::<Library>().retry_upload(&id);
            }
            NativeMenuAction::RetrySync => {
                let library = app.state::<Library>().clone();
                rt.spawn(async move {
                    let _ = library.sync_retry(None).await;
                });
            }
            NativeMenuAction::LeaveRoom => {
                let rooms = app.state::<Rooms>().clone();
                rt.spawn(async move {
                    rooms.leave().await;
                });
            }
            NativeMenuAction::CancelSleep => app.state::<Player>().sleep_cancel(),
            NativeMenuAction::OpenStar => {
                let pay = app.state::<Pay>().clone();
                rt.spawn(async move {
                    pay.open_page(None, None, None).await;
                });
                self.tray().show_window();
                self.tray().hide_menu();
            }
            NativeMenuAction::SetQuality(quality) => {
                if quality == MenuQuality::Uq && !uq_allowed_of(app.store()) {
                    return;
                }
                let mapped = map_stream_quality(quality);
                let _ = app.state::<SettingsHandle>().update(|s| {
                    s.stream_quality = mapped;
                    Ok(())
                });
            }
            NativeMenuAction::ToggleMiniPlayer => {
                self.miniplayer().toggle();
                self.tray().hide_menu();
            }
            NativeMenuAction::Quit => self.tray().quit(),
            NativeMenuAction::Hide => self.tray().hide_menu(),
        }
    }
}
