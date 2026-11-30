use sc_app::{App, Builder};
use sc_rpc::RpcError;

use crate::DesktopSettingsHandle;
use crate::args::{
    ArtistArgs, ColorArgs, HotkeyArgs, IdArgs, PerfModeArgs, PinPlaylistArgs, PresetArgs,
    RenamePlaylistArgs, ReorderPlaylistsArgs, ScopeArgs, SetLayoutArgs, TrackColumnArgs, UrnArgs,
};
use crate::hotkeys::GlobalHotkeys;
use crate::normalize::normalize;
use crate::patch::{DesktopPatch, ResetArgs, apply_patch, apply_reset};
use crate::types::DesktopSettings;
use crate::{pins, theme};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("settings.desktop_patch", patch)
        .method("settings.desktop_reset", reset)
        .method("settings.desktop_set_accent_color", set_accent_color)
        .method("settings.desktop_set_bg_primary", set_bg_primary)
        .method("settings.desktop_set_theme_preset", set_theme_preset)
        .method("settings.desktop_set_perf_mode", set_perf_mode)
        .method("settings.desktop_reset_theme", reset_theme)
        .method("settings.desktop_toggle_sidebar", toggle_sidebar)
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
        .method("settings.desktop_set_global_hotkey", set_global_hotkey)
        .method(
            "settings.desktop_reset_global_hotkeys",
            reset_global_hotkeys,
        )
        .method("settings.desktop_set_layout", set_layout)
        .method("settings.desktop_reset_layout", reset_layout);
}

fn bad_args(message: String) -> RpcError {
    RpcError::new(RpcError::BAD_ARGS, message)
}

fn edit(
    app: &App,
    change: impl FnOnce(&mut DesktopSettings) -> Result<(), String>,
) -> Result<DesktopSettings, RpcError> {
    let (_, next) = app
        .state::<DesktopSettingsHandle>()
        .mutate(|settings| {
            let mut draft = settings.clone();
            change(&mut draft)?;
            normalize(&mut draft);
            *settings = draft;
            Ok(())
        })
        .map_err(bad_args)?;
    Ok(next)
}

async fn patch(app: App, args: DesktopPatch) -> Result<DesktopSettings, RpcError> {
    let (_, next) = app
        .state::<DesktopSettingsHandle>()
        .mutate(|settings| apply_patch(settings, args.0))
        .map_err(bad_args)?;
    Ok(next)
}

async fn reset(app: App, args: Option<ResetArgs>) -> Result<DesktopSettings, RpcError> {
    let keys = args.and_then(|a| a.keys);
    let (_, next) = app
        .state::<DesktopSettingsHandle>()
        .mutate(|settings| apply_reset(settings, keys.as_deref()))
        .map_err(bad_args)?;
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

async fn reset_theme(app: App, _args: Option<()>) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        theme::reset(s);
        Ok(())
    })
}

async fn toggle_sidebar(app: App, _args: Option<()>) -> Result<DesktopSettings, RpcError> {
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
    edit(&app, |s| {
        pins::unpin_playlist(&mut s.pinned_playlists, &args.urn);
        Ok(())
    })
}

async fn rename_pinned_playlist(
    app: App,
    args: RenamePlaylistArgs,
) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        pins::rename_playlist(&mut s.pinned_playlists, &args.urn, &args.title);
        Ok(())
    })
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

async fn set_global_hotkey(app: App, args: HotkeyArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        *s.global_hotkeys.slot(args.action) = args.accelerator;
        Ok(())
    })
}

async fn reset_global_hotkeys(app: App, _args: Option<()>) -> Result<DesktopSettings, RpcError> {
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

async fn reset_layout(app: App, args: ScopeArgs) -> Result<DesktopSettings, RpcError> {
    edit(&app, |s| {
        s.layouts.reset(args.scope);
        Ok(())
    })
}
