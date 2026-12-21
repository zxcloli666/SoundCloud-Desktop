use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::accelerator::{ChordProblem, DomChord, build_accelerator, validate_accelerator};
use crate::{HotkeyAction, HotkeysHandle, HotkeysStatus};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct HotkeysSuspendArgs {
    pub suspended: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct HotkeysValidateArgs {
    #[serde(default)]
    #[ts(optional)]
    pub accelerator: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub code: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub ctrl: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub alt: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub shift: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub meta: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    #[serde(alias = "excludeAction")]
    pub exclude_action: Option<HotkeyAction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HotkeysValidation {
    pub valid: bool,
    pub accelerator: Option<String>,
    pub problem: Option<ChordProblem>,
    #[serde(alias = "duplicateAction")]
    pub duplicate_action: Option<HotkeyAction>,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("hotkeys.status", status)
        .method("hotkeys.set_suspended", set_suspended)
        .method("hotkeys.validate", validate);
}

async fn status(app: App, _: ()) -> Result<HotkeysStatus, RpcError> {
    Ok(app.state::<HotkeysHandle>().status())
}

async fn set_suspended(app: App, args: HotkeysSuspendArgs) -> Result<HotkeysStatus, RpcError> {
    Ok(app.state::<HotkeysHandle>().set_suspended(args.suspended))
}

async fn validate(app: App, args: HotkeysValidateArgs) -> Result<HotkeysValidation, RpcError> {
    let parsed = if let Some(code) = args.code {
        let chord = DomChord {
            code,
            ctrl: args.ctrl.unwrap_or(false),
            alt: args.alt.unwrap_or(false),
            shift: args.shift.unwrap_or(false),
            meta: args.meta.unwrap_or(false),
        };
        build_accelerator(&chord)
    } else if let Some(raw) = args.accelerator {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Ok(HotkeysValidation {
                valid: true,
                accelerator: Some(String::new()),
                problem: None,
                duplicate_action: None,
            });
        }
        validate_accelerator(trimmed)
    } else {
        Err(ChordProblem::Invalid)
    };

    match parsed {
        Ok(accelerator) => {
            if let Some(exclude) = args.exclude_action
                && let Some(owner) = app
                    .state::<HotkeysHandle>()
                    .duplicate_owner(&accelerator, Some(exclude))
            {
                return Ok(HotkeysValidation {
                    valid: false,
                    accelerator: None,
                    problem: Some(ChordProblem::Duplicate),
                    duplicate_action: Some(owner),
                });
            }
            Ok(HotkeysValidation {
                valid: true,
                accelerator: Some(accelerator),
                problem: None,
                duplicate_action: None,
            })
        }
        Err(problem) => Ok(HotkeysValidation {
            valid: false,
            accelerator: None,
            problem: Some(problem),
            duplicate_action: None,
        }),
    }
}
