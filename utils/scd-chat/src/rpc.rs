use sc_app::{App, Builder};
use sc_chat::ConvId;
use sc_chat_app::ChatConvArg;
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::dock::{DockHandle, View};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct DockSetHotkeyArg {
    pub hotkey: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct DockOpenArg {
    pub open: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct DockWidthArg {
    pub width: f64,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct DockShowArg {
    pub view: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct DockTabsArg {
    pub tabs: Vec<ConvId>,
}

pub(crate) fn register(app: &mut Builder) {
    app.method(
        "chat.dock_hotkey",
        |app: App, arg: DockSetHotkeyArg| async move {
            app.state::<DockHandle>()
                .update(|dock| dock.set_hotkey(&arg.hotkey));
            Ok(())
        },
    )
    .method("chat.dock_open", |app: App, arg: DockOpenArg| async move {
        app.state::<DockHandle>()
            .update(|dock| dock.dock_open = arg.open);
        Ok(())
    })
    .method(
        "chat.dock_width",
        |app: App, arg: DockWidthArg| async move {
            app.state::<DockHandle>()
                .update(|dock| dock.set_width(arg.width));
            Ok(())
        },
    )
    .method("chat.dock_show", |app: App, arg: DockShowArg| async move {
        let view = View::parse(&arg.view)
            .ok_or_else(|| RpcError::new(RpcError::BAD_ARGS, "not a dock view"))?;
        app.state::<DockHandle>().update(|dock| dock.show(view));
        Ok(())
    })
    .method(
        "chat.dock_close_tab",
        |app: App, arg: ChatConvArg| async move {
            app.state::<DockHandle>()
                .update(|dock| dock.close_tab(arg.conv));
            Ok(())
        },
    )
    .method("chat.dock_tabs", |app: App, arg: DockTabsArg| async move {
        app.state::<DockHandle>()
            .update(|dock| dock.set_tabs(arg.tabs));
        Ok(())
    });
}
