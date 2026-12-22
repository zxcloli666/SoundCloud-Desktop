use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::{ConvId, is_star_chat};
use sc_chat_app::{ChatConvArg, ChatMembersArg, ChatModerateArg, PublicAction};
use sc_library::Library;
use sc_rpc::RpcError;
use serde_json::Value;

use crate::ui_chat::build_devices::people_list_key;
use crate::ui_chat::time::classify_chat_error;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatThreadUiController;
use super::args::{
    ChatAddMembersOpenArg, ChatAddMembersToggleArg, ChatInfoOpenArg, ChatInfoTabArg, ChatQueryArg,
};
use super::state::{AddMembersLocal, InfoLocal};
use super::types::{ChatAddMembersMode, ChatInfoTab};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_info_open", info_open)
        .method("ui.chat_info_close", info_close)
        .method("ui.chat_info_set_tab", info_set_tab)
        .method("ui.chat_add_members_open", add_members_open)
        .method("ui.chat_add_members_close", add_members_close)
        .method("ui.chat_add_members_query", add_members_query)
        .method("ui.chat_add_members_toggle", add_members_toggle)
        .method("ui.chat_add_members_submit", add_members_submit);
}

async fn info_open(app: App, arg: ChatInfoOpenArg) -> Result<(), RpcError> {
    let tab = arg.tab.unwrap_or(ChatInfoTab::Tracks);
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.info = Some(InfoLocal {
            conv_id: arg.conv.to_string(),
            tab,
            invite_busy: false,
            invite_error: None,
        });
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    activate_info_tab(&app, arg.conv, tab).await;
    Ok(())
}

async fn info_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    let prev = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.public_log.open = false;
        local.info.take().map(|i| i.conv_id)
    };
    if app.drawing() {
        ctrl.sync_modals(&app);
        ctrl.sync_public_log(&app);
    }
    if let Some(conv) = prev.and_then(|s| s.parse::<ConvId>().ok()) {
        let _ = app
            .dispatch_args("chat.embeds_close", ChatConvArg { conv })
            .await;
        let _ = app
            .dispatch_args("chat.gallery_close", ChatConvArg { conv })
            .await;
    }
    Ok(())
}

async fn info_set_tab(app: App, arg: ChatInfoTabArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    let (conv_id, prev_tab) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(info) = local.info.as_mut() else {
            return Ok(());
        };
        let prev = info.tab;
        info.tab = arg.tab;
        (info.conv_id.clone(), prev)
    };
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    if let Ok(conv) = conv_id.parse() {
        if prev_tab == ChatInfoTab::Gallery && arg.tab != ChatInfoTab::Gallery {
            let _ = app
                .dispatch_args("chat.gallery_close", ChatConvArg { conv })
                .await;
        }
        activate_info_tab(&app, conv, arg.tab).await;
    }
    Ok(())
}

async fn activate_info_tab(app: &App, conv: ConvId, tab: ChatInfoTab) {
    match tab {
        ChatInfoTab::Tracks => {
            let _ = app
                .dispatch_args("chat.embeds_open", ChatConvArg { conv })
                .await;
        }
        ChatInfoTab::Members | ChatInfoTab::Staff => {
            let _ = app
                .dispatch_args("chat.public_people", ChatConvArg { conv })
                .await;
        }
        ChatInfoTab::Log => {
            let _ = app.dispatch("ui.chat_public_log_open", Value::Null).await;
        }
        ChatInfoTab::Gallery => {
            let _ = app
                .dispatch_args("chat.gallery_open", ChatConvArg { conv })
                .await;
        }
    }
}

async fn add_members_open(app: App, arg: ChatAddMembersOpenArg) -> Result<(), RpcError> {
    if is_star_chat(arg.conv) && arg.mode == ChatAddMembersMode::Members {
        return Ok(());
    }
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.add_members = Some(AddMembersLocal {
            conv_id: arg.conv.to_string(),
            mode: arg.mode,
            query: String::new(),
            picked: Vec::new(),
            busy: false,
            error: None,
        });
    }
    app.state::<Library>().open(people_list_key(""));
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn add_members_close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.add_members.as_ref().is_some_and(|a| a.busy) {
            return Ok(());
        }
        local.add_members = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn add_members_query(app: App, arg: ChatQueryArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(add) = local.add_members.as_mut() {
            add.query = arg.query.clone();
        }
    }
    app.state::<Library>().open(people_list_key(&arg.query));
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn add_members_toggle(app: App, arg: ChatAddMembersToggleArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatThreadUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(add) = local.add_members.as_mut()
            && !add.busy
        {
            if let Some(pos) = add.picked.iter().position(|u| u.id == arg.user.id) {
                add.picked.remove(pos);
            } else if add.mode == ChatAddMembersMode::Moderator {
                add.picked = vec![arg.user];
            } else {
                add.picked.push(arg.user);
            }
            add.error = None;
        }
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn add_members_submit(app: App, _: ()) -> Result<bool, RpcError> {
    let ctrl = app.state::<ChatThreadUiController>().clone();
    let (conv_id, mode, picked) = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(add) = local.add_members.as_mut() else {
            return Ok(false);
        };
        if add.busy || add.picked.is_empty() {
            return Ok(false);
        }
        add.busy = true;
        add.error = None;
        (add.conv_id.clone(), add.mode, add.picked.clone())
    };
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    let res = match mode {
        ChatAddMembersMode::Members => match conv_id.parse::<ConvId>() {
            Ok(conv) => {
                let users: Vec<String> = picked.iter().map(|u| u.id.clone()).collect();
                app.dispatch_args("chat.member_add", ChatMembersArg { conv, users })
                    .await
            }
            Err(err) => Err(RpcError::new(RpcError::BAD_ARGS, err.to_string())),
        },
        ChatAddMembersMode::Moderator => {
            let user = &picked[0];
            let r = app
                .dispatch_args(
                    "chat.public_moderate",
                    ChatModerateArg {
                        user_id: user.id.clone(),
                        action: PublicAction::Moderator { on: true },
                    },
                )
                .await;
            if r.is_ok() {
                push_toast(
                    &app,
                    ToastTone::Ok,
                    "chat.public.moderator_on",
                    Some(user.name.clone()),
                );
            }
            r
        }
    };
    match res {
        Ok(_) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.add_members = None;
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
            Ok(true)
        }
        Err(err) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                if let Some(add) = local.add_members.as_mut() {
                    add.busy = false;
                    add.error = Some(classify_chat_error(&err.message));
                }
            }
            if app.drawing() {
                ctrl.sync_modals(&app);
            }
            Ok(false)
        }
    }
}
