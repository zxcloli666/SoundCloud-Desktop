use sc_app::{App, Builder};
use sc_rpc::RpcError;
use scd_keychain::ChatError;

use crate::DesktopSettingsHandle;
use crate::args::{
    ArtistArgs, ColorArgs, FolderAssignArgs, FolderCreateArgs, FolderRenameArgs, FolderReorderArgs,
    HotkeyArgs, IdArgs, LayoutScopeArgs, PerfModeArgs, PinPlaylistArgs, PresetArgs,
    RenamePlaylistArgs, ReorderArtistsArgs, ReorderPlaylistsArgs, ScaleStep, ScaleStepArgs,
    SetLayoutArgs, TrackColumnArgs, UrnArgs,
};
use crate::folders;
use crate::hotkeys::{self, GlobalHotkeys};
use crate::normalize::{UI_SCALE_MAX, UI_SCALE_MIN, UI_SCALE_STEP};
use crate::patch::{
    DesktopPatch, DesktopResetArgs, apply_patch, apply_reset, split_wallhaven_patch,
    split_wallhaven_reset,
};
use crate::perf_probe::{PerfProbeInput, PerfProbeOutcome, PerfProbePlan};
use crate::secret::{WALLHAVEN_API_KEY, apply_wallhaven_key};
use crate::types::DesktopSettings;
use crate::{DesktopSettingsFeatures, pins, theme};

pub(crate) fn register_methods_with_features(app: &mut Builder, features: DesktopSettingsFeatures) {
    app.method("settings.desktop_patch", patch)
        .method("settings.desktop_reset", reset)
        .method("settings.desktop_set_accent_color", set_accent_color)
        .method("settings.desktop_set_bg_primary", set_bg_primary)
        .method("settings.desktop_set_theme_preset", set_theme_preset)
        .method("settings.desktop_set_perf_mode", set_perf_mode)
        .method("settings.desktop_perf_probe_plan", perf_probe_plan)
        .method("settings.desktop_report_perf_probe", report_perf_probe)
        .method("settings.desktop_reset_theme", reset_theme);
    if features.desktop_layout {
        app.method("settings.desktop_toggle_sidebar", toggle_sidebar)
            .method("settings.desktop_set_track_column", set_track_column)
            .method("settings.desktop_pin_playlist", pin_playlist)
            .method("settings.desktop_unpin_playlist", unpin_playlist)
            .method(
                "settings.desktop_rename_pinned_playlist",
                rename_pinned_playlist,
            )
            .method(
                "settings.desktop_reorder_pinned_playlists",
                reorder_pinned_playlists,
            )
            .method("settings.desktop_pin_artist", pin_artist)
            .method("settings.desktop_unpin_artist", unpin_artist)
            .method(
                "settings.desktop_refresh_pinned_artist",
                refresh_pinned_artist,
            )
            .method(
                "settings.desktop_reorder_pinned_artists",
                reorder_pinned_artists,
            )
            .method("settings.desktop_set_layout", set_layout)
            .method("settings.desktop_reset_layout", reset_layout)
            .method("settings.desktop_step_scale", step_scale)
            .method("settings.desktop_folder_create", folder_create)
            .method("settings.desktop_folder_rename", folder_rename)
            .method("settings.desktop_folder_delete", folder_delete)
            .method("settings.desktop_folder_assign", folder_assign)
            .method("settings.desktop_folder_reorder", folder_reorder)
            .method("settings.desktop_folder_toggle", folder_toggle);
    }
    if features.hotkeys {
        app.method("settings.desktop_set_global_hotkey", set_global_hotkey)
            .method(
                "settings.desktop_reset_global_hotkeys",
                reset_global_hotkeys,
            );
    }
}

fn bad_args(message: String) -> RpcError {
    RpcError::new(RpcError::BAD_ARGS, message)
}

fn keychain_error(error: ChatError) -> RpcError {
    let code = match error {
        ChatError::KeychainDenied => "keychain_denied",
        ChatError::Keychain => "keychain",
        _ => RpcError::INTERNAL,
    };
    RpcError::new(code, error.to_string())
}

fn edit(
    app: &App,
    change: impl FnOnce(&mut DesktopSettings) -> Result<(), String>,
) -> Result<DesktopSettings, RpcError> {
    app.state::<DesktopSettingsHandle>()
        .edit(change)
        .map_err(bad_args)
}

async fn patch(app: App, mut args: DesktopPatch) -> Result<DesktopSettings, RpcError> {
    let wallhaven = split_wallhaven_patch(&mut args.0).map_err(bad_args)?;
    let handle = app.state::<DesktopSettingsHandle>();
    let keychain = handle.keychain().clone();
    let (_, next) = handle.mutate(|settings| {
        let mut draft = settings.clone();
        apply_patch(&mut draft, args.0).map_err(bad_args)?;
        if let Some(raw) = wallhaven {
            draft.wallhaven_api_key_set =
                apply_wallhaven_key(&keychain, &raw).map_err(keychain_error)?;
        }
        *settings = draft;
        Ok::<(), RpcError>(())
    })?;
    Ok(next)
}

async fn reset(app: App, args: Option<DesktopResetArgs>) -> Result<DesktopSettings, RpcError> {
    let keys = args.and_then(|a| a.keys);
    let (reset_wallhaven, remaining) = split_wallhaven_reset(keys.as_deref());
    let handle = app.state::<DesktopSettingsHandle>();
    let keychain = handle.keychain().clone();
    let (_, next) = handle.mutate(|settings| {
        let mut draft = settings.clone();
        apply_reset(&mut draft, remaining.as_deref()).map_err(bad_args)?;
        if reset_wallhaven {
            keychain
                .delete_secret(WALLHAVEN_API_KEY)
                .map_err(keychain_error)?;
            draft.wallhaven_api_key_set = false;
        }
        *settings = draft;
        Ok::<(), RpcError>(())
    })?;
    Ok(next)
}

async fn set_accent_color(app: App, args: ColorArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| theme::set_accent(s, &args.color))
}

async fn set_bg_primary(app: App, args: ColorArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| theme::set_background(s, &args.color))
}

async fn set_theme_preset(app: App, args: PresetArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        theme::set_preset(s, args.preset);
        Ok(())
    })
}

async fn set_perf_mode(app: App, args: PerfModeArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        theme::set_perf_mode(s, args.mode);
        Ok(())
    })
}

async fn perf_probe_plan(app: App, _: ()) -> Result<PerfProbePlan, RpcError> {
    Ok(app.state::<DesktopSettingsHandle>().perf_probe_plan())
}

async fn report_perf_probe(app: App, args: PerfProbeInput) -> Result<PerfProbeOutcome, RpcError> {
    if !args.median_frame_ms.is_finite()
        || args.median_frame_ms < 0.0
        || args
            .resample_frame_ms
            .is_some_and(|ms| !ms.is_finite() || ms < 0.0)
    {
        return Err(bad_args(
            "frame times must be non-negative finite numbers".to_owned(),
        ));
    }
    Ok(app
        .state::<DesktopSettingsHandle>()
        .apply_perf_probe(&args, cfg!(target_os = "linux")))
}

async fn reset_theme(app: App, _: ()) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        theme::reset(s);
        Ok(())
    })
}

async fn toggle_sidebar(app: App, _: ()) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        s.sidebar_collapsed = !s.sidebar_collapsed;
        Ok(())
    })
}

async fn set_track_column(app: App, args: TrackColumnArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        s.track_columns.set(args.id, args.width);
        Ok(())
    })
}

async fn pin_playlist(app: App, args: PinPlaylistArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        pins::pin_playlist(&mut s.pinned_playlists, args.playlist);
        Ok(())
    })
}

async fn unpin_playlist(app: App, args: UrnArgs) -> Result<DesktopSettings, RpcError> {
    Ok(app
        .state::<DesktopSettingsHandle>()
        .unpin_playlist(&args.urn))
}

async fn rename_pinned_playlist(
    app: App,
    args: RenamePlaylistArgs,
) -> Result<DesktopSettings, RpcError> {
    Ok(app
        .state::<DesktopSettingsHandle>()
        .rename_pinned_playlist(&args.urn, &args.title))
}

async fn reorder_pinned_playlists(
    app: App,
    args: ReorderPlaylistsArgs,
) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        pins::reorder_playlists(&mut s.pinned_playlists, &args.urns);
        Ok(())
    })
}

async fn pin_artist(app: App, args: ArtistArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        pins::pin_artist(&mut s.pinned_artists, args.artist);
        Ok(())
    })
}

async fn unpin_artist(app: App, args: IdArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        pins::unpin_artist(&mut s.pinned_artists, &args.id);
        Ok(())
    })
}

async fn refresh_pinned_artist(app: App, args: ArtistArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        pins::refresh_artist(&mut s.pinned_artists, args.artist);
        Ok(())
    })
}

async fn reorder_pinned_artists(
    app: App,
    args: ReorderArtistsArgs,
) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        pins::reorder_artists(&mut s.pinned_artists, &args.ids);
        Ok(())
    })
}

async fn set_global_hotkey(app: App, args: HotkeyArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        hotkeys::set_binding(&mut s.global_hotkeys, args.action, &args.accelerator)
    })
}

async fn reset_global_hotkeys(app: App, _: ()) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        s.global_hotkeys = GlobalHotkeys::default();
        Ok(())
    })
}

async fn set_layout(app: App, args: SetLayoutArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        s.layouts.set(args.scope, args.entries);
        Ok(())
    })
}

async fn reset_layout(app: App, args: LayoutScopeArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        s.layouts.reset(args.scope);
        Ok(())
    })
}

async fn step_scale(app: App, args: ScaleStepArgs) -> Result<DesktopSettings, RpcError> {
    let next = edit(&app, |s| {
        s.ui_scale = match args.action {
            ScaleStep::In => s.ui_scale.saturating_add(UI_SCALE_STEP).min(UI_SCALE_MAX),
            ScaleStep::Out => s.ui_scale.saturating_sub(UI_SCALE_STEP).max(UI_SCALE_MIN),
            ScaleStep::Reset => 100,
        };
        Ok(())
    })?;
    app.state::<DesktopSettingsHandle>()
        .emit_scale_notice(next.ui_scale);
    Ok(next)
}

async fn folder_create(app: App, args: FolderCreateArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        folders::create_folder(&mut s.playlist_folders, &args.name)
    })
}

async fn folder_rename(app: App, args: FolderRenameArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        folders::rename_folder(&mut s.playlist_folders, &args.id, &args.name)
    })
}

async fn folder_delete(app: App, args: IdArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        folders::delete_folder(&mut s.playlist_folders, &args.id);
        Ok(())
    })
}

async fn folder_assign(app: App, args: FolderAssignArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        folders::assign_playlist(
            &mut s.playlist_folders,
            args.folder_id.as_deref(),
            &args.urn,
        )
    })
}

async fn folder_reorder(app: App, args: FolderReorderArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        folders::reorder_folders(&mut s.playlist_folders, &args.ids);
        Ok(())
    })
}

async fn folder_toggle(app: App, args: IdArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        folders::toggle_folder(&mut s.playlist_folders, &args.id);
        Ok(())
    })
}
