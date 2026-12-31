mod args;
mod columns;
mod enums;
mod folders;
mod hotkeys;
mod import;
mod layouts;
mod layouts_ops;
mod normalize;
mod patch;
pub mod perf_probe;
mod pins;
mod rpc;
mod secret;
mod storage;
mod theme;
mod types;

use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Builder, Event, Slice};
use sc_store::{Doc, Error as StoreError, Store};
use scd_keychain::{ChatError, KeychainHandle, Zeroizing};

pub use args::{HotkeyArgs, ScaleNotice};
pub use columns::{TRACK_COLUMN_MAX, TRACK_COLUMN_MIN, TrackColumnId, TrackColumns};
pub use enums::{
    CloseAction, DiscordRpcMode, DiscordRpcStatus, HomeAside, HomeShelfTab, InterfaceFont,
    LyricsVisualizerStyle, MiniPlayerGameLook, MiniPlayerMode, ObsTheme, PerfMode, PlayerSeekStyle,
    Scheme, StartupPage, ThemePreset, TrayLeftClick, WallpaperRotationOrder,
};
pub use folders::PlaylistFolder;
pub use hotkeys::{GlobalHotkeys, HotkeyAction};
pub use layouts::{
    DECK_ZONES, LayoutEntry, LayoutScope, Layouts, PLAYER_ZONES, Zone, ZoneIds, default_hidden,
    default_zone, stays_last,
};
pub use layouts_ops::{
    is_default_scope, move_entry, place_button, resolve_scope, toggle_entry, zone_ids,
};
pub use normalize::{
    BACKGROUND_BLUR_MAX, BACKGROUND_BLUR_STEP, BACKGROUND_DIM_MAX, BACKGROUND_DIM_STEP,
    BACKGROUND_OPACITY_MAX, BACKGROUND_OPACITY_STEP, DECK_COVER_OPACITY_MAX,
    DECK_COVER_OPACITY_STEP, FONT_NAME_MAX, MINI_PLAYER_OPACITY_MIN,
    MINI_PLAYER_OPACITY_SLIDER_MIN, MINI_PLAYER_OPACITY_STEP, OBS_PORT_MIN, ROTATION_MINUTES,
    UI_SCALE_MAX, UI_SCALE_MIN, UI_SCALE_STEP, clean_font_name,
};
pub use perf_probe::{
    PERF_NOTICE_EVENT, PROBE_DELAY_MS, PROBE_DURATION_MS, PerfNotice, PerfNoticeKind,
    PerfProbeInput, PerfProbeOutcome, PerfProbePlan, RESAMPLE_DELAY_MS, SLOW_FRAME_MS,
    SOFTWARE_RENDERER_PATTERNS, TOAST_DURATION_MS, is_software_renderer,
};
pub use pins::{PinnedArtist, PinnedPlaylist};
pub use secret::WALLHAVEN_API_KEY;
pub use storage::open;
pub use types::{
    DEFAULT_ACCENT, DEFAULT_BACKGROUND_BLUR, DEFAULT_BACKGROUND_DIM, DEFAULT_BACKGROUND_OPACITY,
    DEFAULT_BG, DEFAULT_DECK_COVER_OPACITY, DEFAULT_OBS_PORT, DEFAULT_ROTATION_MINUTES,
    DEFAULT_UI_SCALE, DesktopSettings, OBS_TEMPLATE,
};

pub const SLICE_KEY: &str = "settings.desktop";
pub const SCALE_NOTICE_EVENT: &str = "settings.scale_changed";

const LEGACY_FILE: &str = "sc-settings.json";

#[derive(Clone)]
pub struct DesktopSettingsHandle {
    doc: Doc<DesktopSettings>,
    slice: Slice<DesktopSettings>,
    perf_notice: Event<PerfNotice>,
    scale_notice: Event<ScaleNotice>,
    keychain: KeychainHandle,
    write_lock: Arc<Mutex<()>>,
}

impl DesktopSettingsHandle {
    pub fn get(&self) -> DesktopSettings {
        self.doc.get()
    }

    pub fn read<R>(&self, f: impl FnOnce(&DesktopSettings) -> R) -> R {
        self.doc.read(f)
    }

    pub fn doc(&self) -> &Doc<DesktopSettings> {
        &self.doc
    }

    pub fn slice(&self) -> &Slice<DesktopSettings> {
        &self.slice
    }

    pub fn keychain(&self) -> &KeychainHandle {
        &self.keychain
    }

    pub fn wallhaven_api_key(&self) -> Result<Option<Zeroizing<String>>, ChatError> {
        secret::read_wallhaven_key(&self.keychain)
    }

    pub fn set_wallhaven_api_key(&self, key: &str) -> Result<DesktopSettings, ChatError> {
        let keychain = self.keychain.clone();
        let (_, next) = self.mutate(|settings| -> Result<(), ChatError> {
            settings.wallhaven_api_key_set = secret::apply_wallhaven_key(&keychain, key)?;
            Ok(())
        })?;
        Ok(next)
    }

    pub async fn flush(&self) -> Result<(), StoreError> {
        self.doc.flush().await
    }

    pub fn lighten_for_software_rendering(&self) -> bool {
        let switched = self
            .mutate(|settings| -> Result<bool, ()> {
                if !perf_probe::still_on_default(settings) {
                    return Ok(false);
                }
                settings.perf_mode = PerfMode::Light;
                Ok(true)
            })
            .map(|(changed, _)| changed)
            .unwrap_or(false);
        if switched {
            self.perf_notice.emit(&PerfNotice {
                kind: PerfNoticeKind::SoftwareRenderingAutoLight,
            });
        }
        switched
    }

    pub fn perf_probe_plan(&self) -> PerfProbePlan {
        self.doc.read(perf_probe::probe_plan)
    }

    pub(crate) fn emit_scale_notice(&self, ui_scale: u16) {
        self.scale_notice.emit(&ScaleNotice { ui_scale });
    }

    pub fn apply_perf_probe(&self, input: &PerfProbeInput, is_linux: bool) -> PerfProbeOutcome {
        let outcome = self
            .mutate(|settings| -> Result<PerfProbeOutcome, ()> {
                Ok(perf_probe::evaluate_probe(settings, input, is_linux))
            })
            .map(|(outcome, _)| outcome)
            .unwrap_or(PerfProbeOutcome::Ignored);
        if outcome == PerfProbeOutcome::SwitchedToLight {
            self.perf_notice.emit(&PerfNotice {
                kind: PerfNoticeKind::PerfAutoLight,
            });
        }
        outcome
    }

    pub fn update(&self, change: impl FnOnce(&mut DesktopSettings)) -> DesktopSettings {
        self.edit(|s| {
            change(s);
            Ok(())
        })
        .unwrap_or_else(|_| self.get())
    }

    pub fn set_custom_css_enabled(&self, enabled: bool) -> DesktopSettings {
        self.edit(|s| {
            s.custom_css_enabled = enabled;
            Ok(())
        })
        .unwrap_or_else(|_| self.get())
    }

    pub fn set_custom_font(&self, name: &str, file: &str) -> DesktopSettings {
        self.edit(|s| {
            s.interface_font = InterfaceFont::Custom;
            s.custom_font_name = name.to_owned();
            s.custom_font_file = file.to_owned();
            Ok(())
        })
        .unwrap_or_else(|_| self.get())
    }

    pub fn clear_custom_font(&self) -> DesktopSettings {
        self.edit(|s| {
            s.custom_font_name.clear();
            s.custom_font_file.clear();
            if s.interface_font == InterfaceFont::Custom {
                s.interface_font = InterfaceFont::Inter;
            }
            Ok(())
        })
        .unwrap_or_else(|_| self.get())
    }

    pub fn set_layout(&self, scope: LayoutScope, entries: Vec<LayoutEntry>) -> DesktopSettings {
        self.edit(|s| {
            s.layouts.set(scope, entries);
            Ok(())
        })
        .unwrap_or_else(|_| self.get())
    }

    pub fn reset_layout(&self, scope: LayoutScope) -> DesktopSettings {
        self.edit(|s| {
            s.layouts.reset(scope);
            Ok(())
        })
        .unwrap_or_else(|_| self.get())
    }

    pub fn edit(
        &self,
        change: impl FnOnce(&mut DesktopSettings) -> Result<(), String>,
    ) -> Result<DesktopSettings, String> {
        let (_, next) = self.mutate(|settings| -> Result<(), String> {
            let mut draft = settings.clone();
            change(&mut draft)?;
            normalize::normalize(&mut draft);
            *settings = draft;
            Ok(())
        })?;
        Ok(next)
    }

    pub(crate) fn mutate<R, E>(
        &self,
        f: impl FnOnce(&mut DesktopSettings) -> Result<R, E>,
    ) -> Result<(R, DesktopSettings), E> {
        let _guard = self
            .write_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let current = self.doc.get();
        let mut next = current.clone();
        let out = f(&mut next)?;
        if next != current {
            self.doc.set(next.clone());
            self.slice.set(next.clone());
        }
        Ok((out, next))
    }
}

/// Which optional desktop-setting RPC groups are exposed by the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopSettingsFeatures {
    /// Sidebar, pinned items, window layout and UI scale methods.
    pub desktop_layout: bool,
    /// Global hotkey configuration methods.
    pub hotkeys: bool,
}

impl DesktopSettingsFeatures {
    pub const fn desktop() -> Self {
        Self {
            desktop_layout: true,
            hotkeys: true,
        }
    }
}

impl Default for DesktopSettingsFeatures {
    fn default() -> Self {
        Self::desktop()
    }
}

pub fn register(
    app: &mut Builder,
    store: &Store,
    keychain: &KeychainHandle,
) -> Result<DesktopSettingsHandle, StoreError> {
    register_with_features(app, store, keychain, DesktopSettingsFeatures::desktop())
}

pub fn register_with_features(
    app: &mut Builder,
    store: &Store,
    keychain: &KeychainHandle,
    features: DesktopSettingsFeatures,
) -> Result<DesktopSettingsHandle, StoreError> {
    let legacy_path = app.config().data_dir.join(LEGACY_FILE);
    let doc = open(store, keychain, Some(&legacy_path))?;
    let slice = app.slice(SLICE_KEY, doc.get());
    let perf_notice = app.event::<PerfNotice>(PERF_NOTICE_EVENT);
    let scale_notice = app.event::<ScaleNotice>(SCALE_NOTICE_EVENT);
    let handle = DesktopSettingsHandle {
        doc,
        slice,
        perf_notice,
        scale_notice,
        keychain: keychain.clone(),
        write_lock: Arc::new(Mutex::new(())),
    };
    app.provide(handle.clone());
    rpc::register_methods_with_features(app, features);
    Ok(handle)
}
