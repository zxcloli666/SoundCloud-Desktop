use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::action::ClosePromptAction;
use crate::{TrayHandle, TrayStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ClosePromptChooseArgs {
    pub action: ClosePromptAction,
    pub remember: bool,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("tray.status", status)
        .method("tray.show_window", show_window)
        .method("tray.hide_window", hide_window)
        .method("tray.dismiss_close_prompt", dismiss_close_prompt)
        .method("tray.close_prompt_choose", close_prompt_choose);
}

async fn status(app: App, _: ()) -> Result<TrayStatus, RpcError> {
    Ok(app.state::<TrayHandle>().status())
}

async fn show_window(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<TrayHandle>().show_window();
    Ok(())
}

async fn hide_window(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<TrayHandle>().hide_window();
    Ok(())
}

async fn dismiss_close_prompt(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<TrayHandle>().dismiss_close_prompt();
    Ok(())
}

async fn close_prompt_choose(app: App, args: ClosePromptChooseArgs) -> Result<(), RpcError> {
    app.state::<TrayHandle>()
        .choose_close_prompt(args.action, args.remember)
        .await;
    Ok(())
}
