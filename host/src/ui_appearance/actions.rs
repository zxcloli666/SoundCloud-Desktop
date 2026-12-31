use crate::capabilities::Capabilities;
use sc_app::{App, Builder};
use sc_rpc::RpcError;
use scd_boot::RenderModeSetArgs;
use scd_settings::{
    DesktopSettingsHandle, LayoutScope, move_entry, place_button, resolve_scope, toggle_entry,
};
use scd_themes::ThemesHandle;
use scd_wallpaper::WallpaperHandle;
use serde_json::Value;

use crate::ui_shell::{ToastTone, push_toast};

use super::AppearanceController;
use super::layout_menu::LayoutMenuOpenArgs;
use super::themes::read_chat_nav_visible;
use super::types::{
    AppearanceCustomFontNameArgs, AppearanceLayoutMoveArgs, AppearanceLayoutPlaceArgs,
    AppearanceLayoutResetGroupArgs, AppearanceLayoutToggleArgs, AppearancePickDialogArgs,
    AppearanceRenderModeArgs, AppearanceThemeIdArgs, AppearanceWallpaperDownloadArgs,
    LayoutResetGroup,
};
use super::wallpaper_search::WallpaperSearchAction;

pub(crate) fn register_methods(app: &mut Builder) {
    let caps = *app
        .state::<Capabilities>()
        .unwrap_or(&Capabilities::desktop());
    app.method("ui.appearance_open_theme", open_theme)
        .method("ui.appearance_close_theme", close_theme)
        .method("ui.appearance_pick_font", pick_font)
        .method("ui.appearance_clear_font_error", clear_font_error)
        .method("ui.appearance_set_custom_font_name", set_custom_font_name)
        .method("ui.appearance_render_mode_set", render_mode_set)
        .method("ui.appearance_render_mode_restart", render_mode_restart);
    if caps.wallpaper {
        app.method("ui.appearance_wallpaper_download", wallpaper_download)
            .method("ui.appearance_wallpaper_pick", wallpaper_pick)
            .method(
                "ui.appearance_wallpaper_search_action",
                wallpaper_search_action,
            );
    }
    if caps.desktop_layout {
        app.method("ui.appearance_layout_move", layout_move)
            .method("ui.appearance_layout_toggle", layout_toggle)
            .method("ui.appearance_layout_place", layout_place)
            .method("ui.appearance_layout_reset_group", layout_reset_group)
            .method("ui.layout_menu_open", layout_menu_open)
            .method("ui.layout_menu_close", layout_menu_close);
    }
}

async fn open_theme(app: App, args: AppearanceThemeIdArgs) -> Result<(), RpcError> {
    app.state::<AppearanceController>()
        .set_open_theme(&app, Some(args.id));
    Ok(())
}

async fn close_theme(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<AppearanceController>()
        .set_open_theme(&app, None);
    Ok(())
}

async fn wallpaper_download(
    app: App,
    args: AppearanceWallpaperDownloadArgs,
) -> Result<bool, RpcError> {
    let controller = app.state::<AppearanceController>().clone();
    let hit_id = args.hit_id.clone();
    controller.update_actions(|a| {
        if hit_id.is_some() {
            a.wallpaper_picking_id = hit_id.clone();
        } else {
            a.wallpaper_downloading_url = true;
        }
    });
    let result = app.state::<WallpaperHandle>().download(&args.url).await;
    controller.update_actions(|a| {
        if hit_id.is_some() {
            if a.wallpaper_picking_id == hit_id {
                a.wallpaper_picking_id = None;
            }
        } else {
            a.wallpaper_downloading_url = false;
        }
    });
    match result {
        Ok(_) => {
            push_toast(&app, ToastTone::Ok, "wallpaper.added", None);
            Ok(true)
        }
        Err(_) => {
            push_toast(&app, ToastTone::Bad, "wallpaper.load_error", None);
            Ok(false)
        }
    }
}

async fn wallpaper_pick(app: App, args: AppearancePickDialogArgs) -> Result<bool, RpcError> {
    let controller = app.state::<AppearanceController>().clone();
    controller.update_actions(|a| a.wallpaper_picking_file = true);
    let result = app
        .state::<WallpaperHandle>()
        .pick(args.dialog.unwrap_or_default())
        .await;
    controller.update_actions(|a| a.wallpaper_picking_file = false);
    match result {
        Ok(Some(_)) => {
            push_toast(&app, ToastTone::Ok, "wallpaper.added", None);
            Ok(true)
        }
        Ok(None) => Ok(false),
        Err(_) => {
            push_toast(&app, ToastTone::Bad, "wallpaper.pick_error", None);
            Ok(false)
        }
    }
}

async fn pick_font(app: App, args: AppearancePickDialogArgs) -> Result<bool, RpcError> {
    let controller = app.state::<AppearanceController>().clone();
    controller.update_actions(|a| {
        a.font_picking = true;
        a.font_upload_failed = false;
    });
    let result = app
        .state::<ThemesHandle>()
        .pick_font(args.dialog.unwrap_or_default())
        .await;
    match result {
        Ok(Some(_)) => {
            controller.update_actions(|a| {
                a.font_picking = false;
                a.font_upload_failed = false;
            });
            Ok(true)
        }
        Ok(None) => {
            controller.update_actions(|a| a.font_picking = false);
            Ok(false)
        }
        Err(_) => {
            controller.update_actions(|a| {
                a.font_picking = false;
                a.font_upload_failed = true;
            });
            Ok(false)
        }
    }
}

async fn clear_font_error(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<AppearanceController>()
        .update_actions(|a| a.font_upload_failed = false);
    Ok(())
}

async fn set_custom_font_name(
    app: App,
    args: AppearanceCustomFontNameArgs,
) -> Result<(), RpcError> {
    app.state::<AppearanceController>().set_custom_font_name(
        &app,
        args.name,
        args.immediate.unwrap_or(false),
    );
    Ok(())
}

async fn wallpaper_search_action(app: App, args: WallpaperSearchAction) -> Result<(), RpcError> {
    app.state::<AppearanceController>()
        .apply_wallpaper_search(&app, args);
    Ok(())
}

async fn layout_menu_open(app: App, args: LayoutMenuOpenArgs) -> Result<(), RpcError> {
    app.state::<AppearanceController>()
        .set_open_menu(&app, Some(args.scope));
    Ok(())
}

async fn layout_menu_close(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<AppearanceController>()
        .set_open_menu(&app, None);
    Ok(())
}

async fn layout_move(app: App, args: AppearanceLayoutMoveArgs) -> Result<(), RpcError> {
    let settings = app.state::<DesktopSettingsHandle>();
    let chat_shown = read_chat_nav_visible(app.store());
    let current =
        settings.read(|s| resolve_scope(args.scope, s.layouts.scope(args.scope), chat_shown));
    let next = move_entry(args.scope, &current, &args.from, &args.to);
    settings.set_layout(args.scope, next);
    Ok(())
}

async fn layout_toggle(app: App, args: AppearanceLayoutToggleArgs) -> Result<(), RpcError> {
    let settings = app.state::<DesktopSettingsHandle>();
    let chat_shown = read_chat_nav_visible(app.store());
    let current =
        settings.read(|s| resolve_scope(args.scope, s.layouts.scope(args.scope), chat_shown));
    let next = toggle_entry(args.scope, &current, &args.id);
    settings.set_layout(args.scope, next);
    Ok(())
}

async fn layout_place(app: App, args: AppearanceLayoutPlaceArgs) -> Result<(), RpcError> {
    let settings = app.state::<DesktopSettingsHandle>();
    let current = settings.read(|s| resolve_scope(args.scope, s.layouts.scope(args.scope), true));
    let next = place_button(
        args.scope,
        &current,
        &args.id,
        args.zone,
        args.before.as_deref(),
    );
    settings.set_layout(args.scope, next);
    Ok(())
}

async fn layout_reset_group(
    app: App,
    args: AppearanceLayoutResetGroupArgs,
) -> Result<(), RpcError> {
    let settings = app.state::<DesktopSettingsHandle>();
    match args.group {
        LayoutResetGroup::Sidebar => {
            settings.reset_layout(LayoutScope::Sidebar);
            settings.reset_layout(LayoutScope::Quick);
        }
        LayoutResetGroup::Library => {
            settings.reset_layout(LayoutScope::Library);
        }
        LayoutResetGroup::Home => {
            settings.reset_layout(LayoutScope::Home);
            settings.reset_layout(LayoutScope::Stations);
        }
        LayoutResetGroup::Player => {
            settings.reset_layout(LayoutScope::Player);
        }
        LayoutResetGroup::Deck => {
            settings.reset_layout(LayoutScope::Deck);
        }
    }
    app.state::<AppearanceController>()
        .close_menu_for_group(&app, args.group);
    Ok(())
}

async fn render_mode_set(app: App, args: AppearanceRenderModeArgs) -> Result<bool, RpcError> {
    let controller = app.state::<AppearanceController>().clone();
    controller.update_actions(|a| a.render_mode_saving = true);
    let res = app
        .dispatch_args(
            "render_mode.set",
            RenderModeSetArgs {
                software_rendering: args.software,
            },
        )
        .await;
    controller.update_actions(|a| a.render_mode_saving = false);
    if res.is_err() {
        push_toast(&app, ToastTone::Bad, "render_mode.failed", None);
        return Ok(false);
    }
    Ok(true)
}

async fn render_mode_restart(app: App, _: ()) -> Result<bool, RpcError> {
    let controller = app.state::<AppearanceController>().clone();
    controller.update_actions(|a| a.render_mode_restarting = true);
    let res = app.dispatch("render_mode.restart", Value::Null).await;
    controller.update_actions(|a| a.render_mode_restarting = false);
    if res.is_err() {
        push_toast(&app, ToastTone::Bad, "render_mode.failed", None);
        return Ok(false);
    }
    Ok(true)
}
