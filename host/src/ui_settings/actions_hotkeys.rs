use sc_app::App;
use sc_rpc::RpcError;
use scd_hotkeys::{ChordProblem, HotkeyAction, HotkeysValidateArgs, HotkeysValidation};
use scd_settings::HotkeyArgs;
use scd_storage::StorageRelocateArgs;
use serde_json::Value;

use crate::ui_shell::{ToastTone, push_toast};

use super::actions::ActionsController;
use super::actions_types::{HotkeyProblemView, SettingsRecordHotkeyArgs, SettingsSetHotkeyArgs};

pub(crate) async fn forget_storage(app: App, _: ()) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    if !ctl.try_lock_flag(|s| {
        if s.storage_forgetting {
            return false;
        }
        s.storage_forgetting = true;
        true
    }) {
        return Ok(());
    }
    let res = app
        .dispatch_args(
            "storage.relocate",
            StorageRelocateArgs {
                target: None,
                move_files: false,
            },
        )
        .await;
    match res {
        Ok(_) => {
            let _ = app.dispatch("app.restart", Value::Null).await;
            ctl.edit(|s| s.storage_forgetting = false);
            Ok(())
        }
        Err(err) => {
            ctl.edit(|s| s.storage_forgetting = false);
            push_toast(&app, ToastTone::Bad, "storage.forget_failed", None);
            Err(err)
        }
    }
}

pub(crate) async fn record_hotkey(
    app: App,
    args: SettingsRecordHotkeyArgs,
) -> Result<bool, RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    let val = app
        .dispatch_args(
            "hotkeys.validate",
            HotkeysValidateArgs {
                accelerator: None,
                code: Some(args.code),
                ctrl: Some(args.ctrl),
                alt: Some(args.alt),
                shift: Some(args.shift),
                meta: Some(args.meta),
                exclude_action: Some(args.action),
            },
        )
        .await?;
    let parsed: HotkeysValidation =
        serde_json::from_value(val).map_err(|e| RpcError::internal(e.to_string()))?;
    if !parsed.valid {
        ctl.edit(|s| {
            s.hotkey_problem = Some(HotkeyProblemView {
                action: args.action,
                problem: parsed.problem.unwrap_or(ChordProblem::Invalid),
                duplicate_action: parsed.duplicate_action,
            });
        });
        return Ok(false);
    }
    let Some(accelerator) = parsed.accelerator else {
        return Ok(false);
    };
    save_hotkey_inner(&app, &ctl, args.action, accelerator).await?;
    Ok(true)
}

pub(crate) async fn set_hotkey(app: App, args: SettingsSetHotkeyArgs) -> Result<(), RpcError> {
    let ctl = app.state::<ActionsController>().clone();
    save_hotkey_inner(&app, &ctl, args.action, args.accelerator).await
}

async fn save_hotkey_inner(
    app: &App,
    ctl: &ActionsController,
    action: HotkeyAction,
    accelerator: String,
) -> Result<(), RpcError> {
    ctl.edit(|s| {
        if s.hotkey_problem
            .as_ref()
            .is_some_and(|p| p.action == action)
        {
            s.hotkey_problem = None;
        }
    });
    let res = app
        .dispatch_args(
            "settings.desktop_set_global_hotkey",
            HotkeyArgs {
                action,
                accelerator,
            },
        )
        .await;
    match res {
        Ok(_) => {
            push_toast(app, ToastTone::Ok, "hotkeys.saved", None);
            Ok(())
        }
        Err(err) => {
            push_toast(app, ToastTone::Bad, "hotkeys.save_failed", None);
            Err(err)
        }
    }
}

pub(crate) async fn clear_hotkey_problem(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<ActionsController>()
        .edit(|s| s.hotkey_problem = None);
    Ok(())
}
