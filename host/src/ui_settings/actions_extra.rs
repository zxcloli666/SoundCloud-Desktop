use sc_app::{App, FileFilter, SaveSpec};
use sc_diag_app::{DiagReportResult, DiagSendArgs, DiagTrigger};
use sc_rpc::RpcError;
use sc_scrobble::{ListenbrainzTokenArgs, ScrobbleServiceArgs, Service};
use scd_settings::DesktopSettingsHandle;
use serde_json::Value;

use crate::ui_shell::{ToastTone, push_toast};

use super::actions::ActionsController;
use super::actions_types::{
    ScrobbleTokenError, ScrobbleUiAction, SettingsLbConnectArgs, SettingsScrobbleActionArgs,
};

pub(crate) async fn scrobble_refresh(app: App, _: ()) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.scrobble_refreshing {
            return false;
        }
        s.scrobble_refreshing = true;
        true
    }) {
        return Ok(());
    }
    let res = app.dispatch("scrobble.refresh", Value::Null).await;
    ctl.edit(|s| s.scrobble_refreshing = false);
    if let Err(err) = res {
        push_toast(&app, ToastTone::Bad, "scrobble.refresh_failed", None);
        return Err(err);
    }
    Ok(())
}

pub(crate) async fn scrobble_lb_connect(
    app: App,
    args: SettingsLbConnectArgs,
) -> Result<bool, RpcError> {
    let token = args.token.trim();
    if token.is_empty() {
        return Ok(false);
    }
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.scrobble_lb_connecting {
            return false;
        }
        s.scrobble_lb_connecting = true;
        s.scrobble_lb_error = None;
        true
    }) {
        return Ok(false);
    }
    let res = app
        .dispatch_args(
            "scrobble.listenbrainz_connect",
            ListenbrainzTokenArgs {
                token: token.to_owned(),
            },
        )
        .await;
    match res {
        Ok(_) => {
            ctl.edit(|s| s.scrobble_lb_connecting = false);
            push_toast(&app, ToastTone::Ok, "scrobble.connected", None);
            Ok(true)
        }
        Err(err) => {
            let kind = if err.code.contains("invalid")
                || err.message.to_ascii_lowercase().contains("invalid")
            {
                ScrobbleTokenError::Invalid
            } else {
                ScrobbleTokenError::Network
            };
            ctl.edit(|s| {
                s.scrobble_lb_connecting = false;
                s.scrobble_lb_error = Some(kind);
            });
            push_toast(&app, ToastTone::Bad, "scrobble.connect_failed", None);
            Ok(false)
        }
    }
}

pub(crate) async fn scrobble_lb_clear_error(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<ActionsController>()
        .edit(|s| s.scrobble_lb_error = None);
    Ok(())
}

pub(crate) async fn scrobble_action(
    app: App,
    args: SettingsScrobbleActionArgs,
) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    match args.action {
        ScrobbleUiAction::LastfmCancel => {
            let _ = app
                .dispatch("scrobble.lastfm_auth_cancel", Value::Null)
                .await;
            Ok(())
        }
        ScrobbleUiAction::DisconnectListenbrainz => {
            if !ctl.try_lock_flag(|s| {
                if s.scrobble_lb_connecting {
                    return false;
                }
                s.scrobble_lb_connecting = true;
                true
            }) {
                return Ok(());
            }
            let res = app
                .dispatch_args(
                    "scrobble.disconnect",
                    ScrobbleServiceArgs {
                        service: Service::Listenbrainz,
                    },
                )
                .await;
            ctl.edit(|s| s.scrobble_lb_connecting = false);
            res.map(|_| ())
        }
        other => {
            if !ctl.try_lock_flag(|s| {
                if s.scrobble_lfm_busy {
                    return false;
                }
                s.scrobble_lfm_busy = true;
                true
            }) {
                return Ok(());
            }
            let res = match other {
                ScrobbleUiAction::LastfmStart => {
                    app.dispatch("scrobble.lastfm_auth_start", Value::Null)
                        .await
                }
                ScrobbleUiAction::LastfmFinish => {
                    app.dispatch("scrobble.lastfm_auth_finish", Value::Null)
                        .await
                }
                ScrobbleUiAction::DisconnectLastfm => {
                    app.dispatch_args(
                        "scrobble.disconnect",
                        ScrobbleServiceArgs {
                            service: Service::Lastfm,
                        },
                    )
                    .await
                }
                _ => Ok(Value::Null),
            };
            ctl.edit(|s| s.scrobble_lfm_busy = false);
            res.map(|_| ())
        }
    }
}

pub(crate) async fn send_report(app: App, _: ()) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.report_sending {
            return false;
        }
        s.report_sending = true;
        s.report_failed = false;
        true
    }) {
        return Ok(());
    }
    let res = app
        .dispatch_args(
            "diag.send_report",
            DiagSendArgs {
                trigger: DiagTrigger::Manual,
            },
        )
        .await;
    match res {
        Ok(val) => {
            let parsed = serde_json::from_value::<DiagReportResult>(val).ok();
            ctl.edit(|s| {
                s.report_sending = false;
                s.report_result = parsed;
            });
            push_toast(&app, ToastTone::Ok, "diag.report_sent", None);
            Ok(())
        }
        Err(err) => {
            ctl.edit(|s| {
                s.report_sending = false;
                s.report_failed = true;
            });
            push_toast(&app, ToastTone::Bad, "diag.report_failed", None);
            Err(err)
        }
    }
}

pub(crate) async fn add_css_asset(app: App, _: ()) -> Result<(), RpcError> {
    let res = app.dispatch("themes.css_asset_add", Value::Null).await;
    match res {
        Ok(val) => {
            if !val.is_null() {
                push_toast(&app, ToastTone::Ok, "css.asset_added", None);
            }
            Ok(())
        }
        Err(err) => {
            push_toast(&app, ToastTone::Bad, "css.asset_failed", None);
            Err(err)
        }
    }
}

pub(crate) async fn check_updates(app: App, _: ()) -> Result<(), RpcError> {
    let res = app.dispatch("updater.check", Value::Null).await;
    match res {
        Ok(val) => {
            let phase = val
                .get("phase")
                .and_then(|p| p.get("name"))
                .and_then(Value::as_str);
            let has_release = val.get("release").is_some_and(|r| !r.is_null());
            if phase == Some("error") {
                push_toast(&app, ToastTone::Bad, "updater.failed", None);
            } else if !has_release && phase == Some("idle") {
                push_toast(&app, ToastTone::Ok, "updater.up_to_date", None);
            }
            Ok(())
        }
        Err(err) => {
            push_toast(&app, ToastTone::Bad, "updater.failed", None);
            Err(err)
        }
    }
}

pub(crate) async fn pick_obs_txt(app: App, _: ()) -> Result<Option<String>, RpcError> {
    let spec = SaveSpec {
        title: None,
        name: "now-playing.txt".to_owned(),
        filter: Some(FileFilter::new(Some("Text".to_owned()), &["txt"])),
        directory: None,
    };
    let picked = app.ports().picker.save(spec).await?;
    let Some(path) = picked else {
        return Ok(None);
    };
    let text = path.to_string_lossy().into_owned();
    if let Err(err) = app.state::<DesktopSettingsHandle>().edit(|s| {
        s.obs_txt_path = text.clone();
        Ok(())
    }) {
        push_toast(&app, ToastTone::Bad, "obs.save_failed", None);
        return Err(RpcError::new(RpcError::BAD_ARGS, err));
    }
    Ok(Some(text))
}
