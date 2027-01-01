use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder, Slice};
use sc_player::PlayerOutputSet;
use sc_rpc::RpcError;
use scd_autostart::{AutostartSetEnabledArgs, AutostartSetMinimizedArgs};
use serde_json::Value;

use crate::ui_shell::{ToastTone, push_toast};

use super::actions_extra::{
    add_css_asset, check_updates, scrobble_action, scrobble_lb_clear_error, scrobble_lb_connect,
    scrobble_refresh, send_report,
};
use super::actions_hotkeys::{clear_hotkey_problem, forget_storage, record_hotkey, set_hotkey};
use super::actions_types::{
    CacheClearKind, SettingsActionsView, SettingsAutostartArgs, SettingsAutostartMinArgs,
    SettingsClearCacheArgs, SettingsOutputArgs,
};

#[derive(Clone)]
pub(crate) struct ActionsController {
    state: Arc<Mutex<SettingsActionsView>>,
    slice: Slice<SettingsActionsView>,
}

impl ActionsController {
    pub(crate) fn new(slice: Slice<SettingsActionsView>) -> Self {
        Self {
            state: Arc::new(Mutex::new(SettingsActionsView::default())),
            slice,
        }
    }

    pub(crate) fn edit(&self, f: impl FnOnce(&mut SettingsActionsView)) {
        let next = {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            f(&mut guard);
            guard.clone()
        };
        self.slice.set_if_changed(next);
    }

    pub(crate) fn try_lock_flag(&self, f: impl FnOnce(&mut SettingsActionsView) -> bool) -> bool {
        let next = {
            let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if !f(&mut guard) {
                return false;
            }
            guard.clone()
        };
        self.slice.set_if_changed(next);
        true
    }
}

pub(crate) fn register(app: &mut Builder, slice: Slice<SettingsActionsView>) {
    let caps = *app
        .state::<crate::capabilities::Capabilities>()
        .unwrap_or(&crate::capabilities::Capabilities::desktop());
    app.provide(ActionsController::new(slice));
    app.method("ui.settings_set_output", set_output);
    if caps.autostart {
        app.method("ui.settings_set_autostart", set_autostart)
            .method("ui.settings_set_autostart_minimized", set_autostart_min);
    }
    app.method("ui.settings_clear_cache", clear_cache);
    app.method("ui.settings_start_cache_likes", start_cache_likes);
    if caps.desktop_layout {
        app.method("ui.settings_forget_storage", forget_storage);
    }
    if caps.hotkeys {
        app.method("ui.settings_record_hotkey", record_hotkey)
            .method("ui.settings_set_hotkey", set_hotkey)
            .method("ui.settings_clear_hotkey_problem", clear_hotkey_problem);
    }
    app.method("ui.settings_scrobble_refresh", scrobble_refresh);
    app.method("ui.settings_scrobble_lb_connect", scrobble_lb_connect);
    app.method(
        "ui.settings_scrobble_lb_clear_error",
        scrobble_lb_clear_error,
    );
    app.method("ui.settings_scrobble_action", scrobble_action);
    app.method("ui.settings_send_report", send_report);
    app.method("ui.settings_add_css_asset", add_css_asset);
    if caps.updater {
        app.method("ui.settings_check_updates", check_updates);
    }
}

async fn set_output(app: App, args: SettingsOutputArgs) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.output_switching {
            return false;
        }
        s.output_switching = true;
        true
    }) {
        return Ok(());
    }
    let result = app
        .dispatch_args(
            "output.set",
            PlayerOutputSet {
                device: args.device,
            },
        )
        .await;
    ctl.edit(|s| s.output_switching = false);
    match result {
        Ok(_) => {
            push_toast(&app, ToastTone::Ok, "audio.device_switched", None);
            Ok(())
        }
        Err(err) => {
            let reason = (!err.message.is_empty()).then(|| err.message.clone());
            push_toast(&app, ToastTone::Bad, "audio.device_failed", reason);
            Err(err)
        }
    }
}

async fn set_autostart(app: App, args: SettingsAutostartArgs) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.autostart_saving {
            return false;
        }
        s.autostart_saving = true;
        true
    }) {
        return Ok(());
    }
    let result = app
        .dispatch_args(
            "autostart.set_enabled",
            AutostartSetEnabledArgs {
                enabled: args.enabled,
                reason: args.reason.unwrap_or_default(),
            },
        )
        .await;
    ctl.edit(|s| s.autostart_saving = false);
    match result {
        Ok(val) => {
            if val.get("enabled").and_then(Value::as_bool) != Some(args.enabled) {
                push_toast(&app, ToastTone::Warn, "autostart.denied", None);
            }
            Ok(())
        }
        Err(err) => {
            push_toast(&app, ToastTone::Bad, "autostart.failed", None);
            Err(err)
        }
    }
}

async fn set_autostart_min(app: App, args: SettingsAutostartMinArgs) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.autostart_saving {
            return false;
        }
        s.autostart_saving = true;
        true
    }) {
        return Ok(());
    }
    let result = app
        .dispatch_args(
            "autostart.set_minimized",
            AutostartSetMinimizedArgs {
                start_minimized: args.start_minimized,
            },
        )
        .await;
    ctl.edit(|s| s.autostart_saving = false);
    if let Err(err) = result {
        push_toast(&app, ToastTone::Bad, "autostart.failed", None);
        return Err(err);
    }
    Ok(())
}

async fn clear_cache(app: App, args: SettingsClearCacheArgs) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.cache_clearing.is_some() {
            return false;
        }
        s.cache_clearing = Some(args.kind);
        true
    }) {
        return Ok(());
    }
    let method = match args.kind {
        CacheClearKind::Audio => "cache.clear",
        CacheClearKind::Liked => "cache.clear_liked",
        CacheClearKind::Images => "image_cache.clear",
        CacheClearKind::Video => "video.cache_clear",
    };
    let result = app.dispatch(method, Value::Null).await;
    if result.is_ok() {
        let _ = app
            .dispatch("ui.settings_storage_refresh", Value::Null)
            .await;
    }
    ctl.edit(|s| s.cache_clearing = None);
    match result {
        Ok(_) => {
            push_toast(&app, ToastTone::Ok, "cache.cleared", None);
            Ok(())
        }
        Err(err) => {
            push_toast(&app, ToastTone::Bad, "cache.clear_failed", None);
            Err(err)
        }
    }
}

async fn start_cache_likes(app: App, _: ()) -> Result<u32, RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.cache_likes_starting {
            return false;
        }
        s.cache_likes_starting = true;
        s.cache_likes_error = None;
        true
    }) {
        return Ok(0);
    }
    let result = app
        .dispatch("ui.offline_start_cache_likes", Value::Null)
        .await;
    match result {
        Ok(val) => {
            let count = val.as_u64().unwrap_or(0) as u32;
            ctl.edit(|s| s.cache_likes_starting = false);
            if count == 0 {
                push_toast(&app, ToastTone::Info, "cache.likes_empty", None);
            }
            Ok(count)
        }
        Err(err) => {
            let code = err.code.clone();
            ctl.edit(|s| {
                s.cache_likes_starting = false;
                s.cache_likes_error = Some(code);
            });
            push_toast(&app, ToastTone::Bad, "cache.likes_failed", None);
            Err(err)
        }
    }
}
