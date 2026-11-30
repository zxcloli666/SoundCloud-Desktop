use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::accelerator::{ChordProblem, validate_accelerator};
use crate::{HotkeysHandle, HotkeysStatus};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HotkeysSuspendArgs {
    pub suspended: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HotkeysValidateArgs {
    pub accelerator: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HotkeysValidation {
    pub valid: bool,
    pub accelerator: Option<String>,
    pub problem: Option<ChordProblem>,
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

async fn validate(_: App, args: HotkeysValidateArgs) -> Result<HotkeysValidation, RpcError> {
    let trimmed = args.accelerator.trim();
    if trimmed.is_empty() {
        return Ok(HotkeysValidation {
            valid: true,
            accelerator: Some(String::new()),
            problem: None,
        });
    }
    match validate_accelerator(trimmed) {
        Ok(accelerator) => Ok(HotkeysValidation {
            valid: true,
            accelerator: Some(accelerator),
            problem: None,
        }),
        Err(problem) => Ok(HotkeysValidation {
            valid: false,
            accelerator: None,
            problem: Some(problem),
        }),
    }
}
